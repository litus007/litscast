#!/usr/bin/env python3
"""Turn a local whisper.cpp build into a transcriber for Litscast.

Run it as the transcriber's program:

  litscast transcribe start -- python scripts/whisper-captions.py \
      --whisper /path/to/whisper-cli --model /path/to/ggml-base.bin --language ca

Litscast writes 16 kHz mono signed 16-bit little-endian PCM (the program mix)
to this script's stdin. Every --chunk seconds (5 by default) it writes that
audio to a temporary WAV file, runs whisper-cli on it, strips the timestamps
from its lines and prints each caption line on stdout, which Litscast stores
under the subtitle data key. Logs and errors go to stderr. Arguments after
`--` are passed to whisper-cli as they are (for example `-- -t 4`).
"""
import argparse
import os
import re
import shlex
import subprocess
import sys
import tempfile
import wave

RATE = 16_000
BYTES_PER_SECOND = RATE * 2
TIMESTAMP = re.compile(
    r"^\s*\[?\d{1,2}:\d{2}(?::\d{2})?[.,]\d{3}\s*-->\s*\d{1,2}:\d{2}(?::\d{2})?[.,]\d{3}\]?\s*(.*)$"
)
SKIP = {"", "[BLANK_AUDIO]", "(silence)", "[silence]", "[MUSIC]", "[Music]"}


def caption_lines(output):
    """The caption text lines in whisper.cpp's stdout, without timestamps."""
    lines = [line.strip() for line in output.splitlines() if line.strip()]
    stamped = []
    for line in lines:
        match = TIMESTAMP.match(line)
        if match:
            stamped.append(match.group(1).strip())
    # With timestamps, only those lines are speech; other lines are logs.
    # Without any (whisper-cli -nt), every line is speech.
    text_lines = stamped if stamped else lines
    return [text for text in text_lines if text not in SKIP]


def transcribe(args, pcm):
    """Run whisper-cli on one PCM chunk and print its caption lines."""
    # 16-bit samples: drop a trailing odd byte.
    if len(pcm) % 2:
        pcm = pcm[:-1]
    if not pcm:
        return 0
    handle, path = tempfile.mkstemp(suffix=".wav")
    os.close(handle)
    try:
        with wave.open(path, "wb") as wav:
            wav.setnchannels(1)
            wav.setsampwidth(2)
            wav.setframerate(RATE)
            wav.writeframes(pcm)
        command = shlex.split(args.whisper) + ["-m", args.model, "-f", path]
        if args.language:
            command += ["-l", args.language]
        command += args.extra
        try:
            done = subprocess.run(
                command, capture_output=True, text=True, encoding="utf-8", errors="replace"
            )
        except OSError as error:
            print(
                f"whisper-captions: couldn't run {args.whisper!r}: {error}",
                file=sys.stderr,
                flush=True,
            )
            raise SystemExit(1)
        if done.returncode != 0:
            error = (done.stderr or done.stdout).strip().splitlines()
            print(
                f"whisper-captions: {args.whisper} exited {done.returncode}: "
                f"{error[-1] if error else 'no message'}",
                file=sys.stderr,
                flush=True,
            )
            return 0
        lines = caption_lines(done.stdout)
        for line in lines:
            print(line, flush=True)
        return len(lines)
    finally:
        try:
            os.unlink(path)
        except OSError:
            pass


def main():
    parser = argparse.ArgumentParser(
        description="Run whisper.cpp on Litscast's program audio and print caption lines."
    )
    parser.add_argument("--whisper", default="whisper-cli",
                        help="the whisper.cpp command, with a space for its arguments "
                             "(default: whisper-cli in PATH)")
    parser.add_argument("--model", required=True,
                        help="the whisper.cpp model file, like ggml-base.bin")
    parser.add_argument("--language", help="the language, like ca or en (auto if absent)")
    parser.add_argument("--chunk", type=float, default=5.0,
                        help="seconds of audio per whisper run (default: 5)")
    parser.add_argument("--min-chunk", type=float, default=0.5,
                        help="at the end, transcribe at least this many seconds (default: 0.5)")
    parser.add_argument("extra", nargs=argparse.REMAINDER,
                        help="arguments for whisper-cli, after --")
    args = parser.parse_args()
    args.extra = [arg for arg in args.extra if arg != "--"]
    if args.chunk <= 0:
        parser.error("--chunk must be more than 0")
    chunk_bytes = max(2, int(args.chunk * BYTES_PER_SECOND)) // 2 * 2
    tail_bytes = max(2, int(args.min_chunk * BYTES_PER_SECOND)) // 2 * 2

    buffer = bytearray()
    fd = sys.stdin.fileno()
    while True:
        try:
            data = os.read(fd, 65536)
        except OSError:
            break
        if not data:
            break
        buffer += data
        while len(buffer) >= chunk_bytes:
            chunk = bytes(buffer[:chunk_bytes])
            del buffer[:chunk_bytes]
            transcribe(args, chunk)
    if len(buffer) >= tail_bytes:
        transcribe(args, bytes(buffer))


if __name__ == "__main__":
    main()
