#!/usr/bin/env python3
"""whisper-captions.py, the bridge from whisper.cpp's output to the transcriber's
caption lines, run against a simulated whisper-cli. Run directly with python."""
import json
import os
import subprocess
import sys
import tempfile
import wave
from pathlib import Path

ADAPTER = Path(__file__).resolve().parents[1] / "whisper-captions.py"

FAKE_WHISPER = r"""
import json, sys, wave
args = sys.argv[1:]
log = args[args.index("--log") + 1]
wav_path = args[args.index("-f") + 1]
with wave.open(wav_path, "rb") as w:
    info = (w.getnchannels(), w.getsampwidth(), w.getframerate(), w.getnframes())
    pcm = w.readframes(info[3])
loud = sum(1 for i in range(0, len(pcm) - 1, 2) if abs(int.from_bytes(pcm[i:i+2], "little", signed=True)) > 2000)
with open(log, "a", encoding="utf-8") as f:
    f.write(json.dumps({"args": args, "info": info, "loud": loud}) + "\n")
if loud < 1000:
    print("[BLANK_AUDIO]")
elif "--log" in args and "plain" in args:
    print("Text pla sense temps")
else:
    print("whisper_init: loading model")
    print("[00:00:00.000 --> 00:00:01.500]   Hola des del whisper")
    print("[00:00:01.500 --> 00:00:03.000]   Segona frase")
"""


def pcm(seconds, value):
    frame = int(value).to_bytes(2, "little", signed=True)
    return frame * int(16_000 * seconds)


def main():
    with tempfile.TemporaryDirectory() as tmp:
        fake = Path(tmp) / "fake-whisper.py"
        fake.write_text(FAKE_WHISPER, encoding="utf-8")
        log = Path(tmp) / "log.jsonl"
        model = Path(tmp) / "ggml-test.bin"
        model.write_bytes(b"model")

        def run(extra, audio):
            command = [
                sys.executable, str(ADAPTER), "--whisper",
                f'"{sys.executable}" "{fake}"',
                "--model", str(model), "--language", "ca", "--chunk", "1",
                "--min-chunk", "0.5", "--", "--log", str(log), *extra,
            ]
            done = subprocess.run(command, input=audio, capture_output=True)
            assert done.returncode == 0, done.stderr.decode()
            return done.stdout.decode("utf-8", "replace").splitlines(), done.stderr.decode("utf-8", "replace")

        # Two one-second chunks of tone, one of silence, and a short tail
        # that is below --min-chunk.
        audio = pcm(1, 12000) + pcm(1, 9000) + pcm(1, 0) + pcm(0.2, 12000)
        lines, err = run([], audio)
        assert lines == [
            "Hola des del whisper",
            "Segona frase",
            "Hola des del whisper",
            "Segona frase",
        ], lines
        assert err == "", err

        calls = [json.loads(line) for line in log.read_text(encoding="utf-8").splitlines()]
        assert len(calls) == 3, calls  # the 0.2 s tail is not run
        for call in calls:
            assert call["info"] == [1, 2, 16000, 16000], call["info"]
            assert "-m" in call["args"] and str(model) in call["args"]
            assert "-l" in call["args"] and "ca" in call["args"]
        assert calls[0]["loud"] > 1000 and calls[1]["loud"] > 1000 and calls[2]["loud"] == 0

        # Plain text output (whisper-cli with -nt, say) passes through too.
        log.unlink()
        lines, err = run(["plain"], pcm(1, 12000))
        assert lines == ["Text pla sense temps"], lines
        assert err == "", err

        # A missing whisper program names the failure on stderr.
        command = [
            sys.executable, str(ADAPTER), "--whisper", str(Path(tmp) / "no-such-whisper"),
            "--model", str(model), "--chunk", "1",
        ]
        done = subprocess.run(command, input=pcm(1, 12000), capture_output=True)
        assert done.returncode != 0, done.returncode
        assert "whisper-captions:" in done.stderr.decode("utf-8", "replace")
    print("whisper-captions: ok")


if __name__ == "__main__":
    main()
