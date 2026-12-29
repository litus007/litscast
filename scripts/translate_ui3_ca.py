#!/usr/bin/env python3
"""Catalan translation, batch 3: history, library, devices, hotkeys, diagnostics."""
import os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, "crates", "litscast-rune", "src")

MAP = {
    # history.rs
    '"Checking…"': '"Comprovant…"',
    '"Unexpected engine reply: {e}"': '"Resposta inesperada del motor: {e}"',
    '"This engine is too old to keep history. Update Litscast on its computer."': '"Aquest motor és massa antic per guardar historial. Actualitza Litscast al seu ordinador."',
    '"Couldn’t read history. {why}"': '"No s’ha pogut llegir l’historial. {why}"',
    '"the setup"': '"la configuració"',
    '"Restored {} from {point}"': '"Restaurada {} des de {point}"',
    '"Restore undone"': '"Restaura el que s’ha desfet"',
    '"The setup just changed. Check what restoring changes now."': '"La configuració acaba de canviar. Comprova ara què canvia la restauració."',
    '"Couldn’t restore: {message}"': '"No s’ha pogut restaurar: {message}"',
    '"{said}. {}"': '"{said}. {}"',
    '"The setup changed again, so nothing was undone. See Edit › History."': '"La configuració ha canviat de nou, així que no s’ha desfet res. Vegeu Edició › Historial."',
    '"Couldn’t undo: {message}"': '"No s’ha pogut desfer: {message}"',
    '"Couldn’t save the checkpoint: {message}"': '"No s’ha pogut desar el punt de control: {message}"',
    '"Optional"': '"Opcional"',
    '"Note"': '"Nota"',
    '"Use a name of up to 80 characters."': '"Fes servir un nom de fins a 80 caràcters."',
    '"Use a note of up to 500 characters."': '"Fes servir una nota de fins a 500 caràcters."',
    '"Saving…"': '"Desant…"',
    '"Save"': '"Desa"',
    '"Cancel"': '"Cancel·la"',
    '"Save Checkpoint"': '"Desa el punt de control"',
    '"{under} · {}"': '"{under} · {}"',
    '"{under} · {detail}"': '"{under} · {detail}"',
    '"{}{title}, {time}{}"': '"{}{title}, {time}{}"',
    '"Checkpoint: "': '"Punt de control: "',
    '", current setup"': '", configuració actual"',
    '"Checkpoint"': '"Punt de control"',
    '"Current"': '"Actual"',
    '"Try Again"': '"Torna-ho a provar"',
    '"No history yet"': '"Encara no hi ha historial"',
    '"Reading history…"': '"Llegint l’historial…"',
    '"Versions"': '"Versions"',
    '"Unknown date"': '"Data desconeguda"',
    '"Reading older versions…"': '"Llegint versions anteriors…"',
    '"Restore Only This"': '"Restaura només això"',
    '"Restore only {}"': '"Restaura només {}"',
    '"Selected version"': '"Versió seleccionada"',
    '"Switch to “{name}” to restore it."': '"Canvia a «{name}» per restaurar-la."',
    '"Scene Collections…"': '"Col·leccions d’escenes…"',
    '"Checking what restoring changes…"': '"Comprovant què canvia la restauració…"',
    '"This is the current setup. Choose an earlier version to restore it."': '"Aquesta és la configuració actual. Tria una versió anterior per restaurar-la."',
    '"Same as the current setup."': '"Igual que la configuració actual."',
    '"What restoring changes"': '"Què canvia la restauració"',
    '"Save Checkpoint…"': '"Desa un punt de control…"',
    '"All scene collections"': '"Totes les col·leccions d’escenes"',
    '"Restoring…"': '"Restaurant…"',
    '"Restore"': '"Restaura"',
    '"History"': '"Historial"',
    # library.rs
    '"{text} ({})"': '"{text} ({})"',
    '"Invalid library: {e}"': '"Biblioteca no vàlida: {e}"',
    '"Profile"': '"Perfil"',
    '"Profiles"': '"Perfils"',
    '"Scene Collection"': '"Col·lecció d’escenes"',
    '"Scene Collections"': '"Col·leccions d’escenes"',
    '"Switch to {what} {}"': '"Canvia a {what} {}"',
    '"In use"': '"En ús"',
    '"Untitled"': '"Sense títol"',
    '"Switch"': '"Canvia"',
    '"Switch to {title}"': '"Canvia a {title}"',
    '"Rename"': '"Canvia el nom"',
    '"{verb} {title}"': '"{verb} {title}"',
    '"Litscast switches to “{}” first. "': '"Litscast primer canvia a «{}». "',
    '"The file is kept in the library’s deleted folder."': '"El fitxer es guarda a la carpeta d’eliminats de la biblioteca."',
    '"Remove {title}"': '"Elimina {title}"',
    '"Remove “{title}”?"': '"Eliminar «{title}»?"',
    '"The library changed. Check the selection and try again."': '"La biblioteca ha canviat. Comprova la selecció i torna-ho a provar."',
    '"New"': '"Nou"',
    '"Use one line of up to 120 characters."': '"Fes servir una línia de fins a 120 caràcters."',
    '"New…"': '"Nou…"',
    '"New {}"': '"Nou {}"',
    '"No {}s yet"': '"Encara no hi ha {}"',
    '"Reading library…"': '"Llegint la biblioteca…"',
    '"Refresh"': '"Actualitza"',
    '"Profiles and Scene Collections"': '"Perfils i col·leccions d’escenes"',
    # properties/devices.rs
    '"Choose window…"': '"Tria una finestra…"',
    '"Choose screen…"': '"Tria una pantalla…"',
    '"Choose on the engine’s desktop."': '"Tria a l’escriptori del motor."',
    '"Waiting for the sharing dialog…"': '"Esperant el diàleg per compartir…"',
    '"Choose on the desktop."': '"Tria a l’escriptori."',
    '"Sharing"': '"Compartint"',
    '"Looking for devices…"': '"Buscant dispositius…"',
    '" · unavailable"': '" · no disponible"',
    '"Device"': '"Dispositiu"',
    '"Camera"': '"Càmera"',
    '"Main display"': '"Pantalla principal"',
    '"Display"': '"Pantalla"',
    '"Application"': '"Aplicació"',
    '"Any window"': '"Qualsevol finestra"',
    '"{title} · {}×{}"': '"{title} · {}×{}"',
    '"Window"': '"Finestra"',
    '"The source will switch when recording stops."': '"La font canviarà quan s’aturi la gravació."',
    '"Auto"': '"Automàtic"',
    '"Resolution"': '"Resolució"',
    '"Frame rate"': '"Freqüència de fotogrames"',
    '"Not running: no scene or output uses it now."': '"Aturada: cap escena ni sortida la fan servir ara."',
    '"Opening…"': '"Obrint…"',
    '"Not running."': '"Aturada."',
    '"Running."': '"En marxa."',
    '"Opened at {size}, {opened} fps."': '"Oberta a {size}, {opened} fps."',
    '"Opened at {size}, {opened} fps, but no frames are arriving."': '"Oberta a {size}, {opened} fps, però no arriben fotogrames."',
    '"Receiving {size} at {rate} fps"': '"Rebent {size} a {rate} fps"',
    '" (set to {opened}; the camera sends fewer)"': '" (configurat a {opened}; la càmera n’envia menys)"',
    '"System default"': '"Per defecte del sistema"',
    '"Microphone"': '"Micròfon"',
    '"Default"': '"Per defecte"',
    '"Input {n}"': '"Entrada {n}"',
    '"{name} · mono"': '"{name} · mono"',
    '"Inputs {n} + {} · stereo"': '"Entrades {n} + {} · estèreo"',
    '"Channels"': '"Canals"',
    '"Input channels"': '"Canals d’entrada"',
    '" · playing"': '" · reproduint"',
    '"Excluded apps"': '"Aplicacions excloses"',
    '"Include app"': '"Inclou una aplicació"',
    '"Exclude"': '"Exclou"',
    '"No other apps found."': '"No s’han trobat altres aplicacions."',
    '"Exclude application"': '"Exclou una aplicació"',
    '"Choose an app…"': '"Tria una aplicació…"',
    # hotkeys.rs
    '"Invalid hotkey reply: {e}"': '"Resposta de drecera no vàlida: {e}"',
    '"The profile or its shortcuts changed. Review them and try again."': '"El perfil o les seves dreceres han canviat. Revisa-les i torna-ho a provar."',
    '"That action is no longer available."': '"Aquesta acció ja no està disponible."',
    '"Already assigned to “{}”."': '"Ja assignada a «{}»."',
    '"Press the keys, Escape to cancel"': '"Prem les tecles, Escape per cancel·lar"',
    '"Set a hotkey"': '"Defineix una drecera"',
    '"{}: {description}"': '"{}: {description}"',
    '"Press the keys… (Esc cancels)"': '"Prem les tecles… (Esc cancel·la)"',
    '"Set…"': '"Defineix…"',
    '"Clear the hotkey for {}"': '"Esborra la drecera de {}"',
    '"Works while Litscast is in front."': '"Funciona mentre Litscast és al davant."',
    '"Reading hotkeys…"': '"Llegint les dreceres…"',
    '"Hotkeys are saved as you set them."': '"Les dreceres es desen a mesura que les defineixes."',
    '"Registering hotkeys…"': '"Registrant les dreceres…"',
    # hotkeys/rows.rs
    '"Cover or uncover"': '"Tapa o destapa"',
    '"Cover"': '"Tapa"',
    '"Uncover"': '"Destapa"',
    '"Streaming"': '"Retransmissió"',
    '"Replay Buffer"': '"Búfer de repetició"',
    '"Marker"': '"Marca"',
    '"Switch to “{}”"': '"Canvia a «{}»"',
    '"Studio Mode"': '"Mode estudi"',
    '"Studio Mode on or off"': '"Activa o desactiva el mode estudi"',
    '"Transition (preview to program)"': '"Transició (previsualització al programa)"',
    '"Toggle mute:"': '"Commuta el silenci:"',
    '"Push to talk:"': '"Prémer per parlar:"',
    '"Push to mute:"': '"Prèmer per silenciar:"',
    '"{verb} “{}”"': '"{verb} «{}»"',
    '"Zoom to mouse in “{}”"': '"Zoom al ratolí a «{}»"',
    '"Show or hide “{}” in “{}”"': '"Mostra o amaga «{}» a «{}»"',
    '"{key} {text}"': '"{key} {text}"',
    '"{key} {other}"': '"{key} {other}"',
    '"Other"': '"Altres"',
    # diagnostics.rs
    '"Recovery"': '"Recuperació"',
    '"Recovery ({interrupted})"': '"Recuperació ({interrupted})"',
    '"Checks"': '"Comprovacions"',
    '"Errors"': '"Errors"',
    '"Report a Bug"': '"Informa d’un error"',
    '"Diagnostics"': '"Diagnòstics"',
    '"The engine returned an unreadable response."': '"El motor ha retornat una resposta il·legible."',
    '"Sensitive detail omitted."': '"Detall sensible omès."',
    '"Couldn’t show the file: {error}"': '"No s’ha pogut mostrar el fitxer: {error}"',
}

FILES = [
    "history.rs", "library.rs", "properties/devices.rs",
    "hotkeys.rs", "hotkeys/rows.rs", "diagnostics.rs",
]


def main():
    changed = 0
    for rel in FILES:
        path = os.path.join(SRC, *rel.split("/"))
        if not os.path.exists(path):
            continue
        with open(path, "r", encoding="utf-8") as f:
            text = f.read()
        orig = text
        for old, new in MAP.items():
            if old != new and old in text:
                text = text.replace(old, new)
        if text != orig:
            with open(path, "w", encoding="utf-8", newline="\n") as f:
                f.write(text)
            changed += 1
            print("translated", rel)
    print("files changed:", changed)


if __name__ == "__main__":
    main()
