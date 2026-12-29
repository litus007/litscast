# -*- coding: utf-8 -*-
"""Traduccions al català (7a tanda): textos visibles que quedaven en anglès."""
R = {
'crates/litscast-rune/src/canvas.rs': [
 ('"{name} stopped. {}"', '"{name} aturat. {}"'),
],
'crates/litscast-rune/src/canvas/menus.rs': [
 ('"Put the preview on air with {label}"', '"Posa la previsualització a l’aire amb {label}"'),
 ('"Large Canvas Monitor"', '"Monitor gran del llenç"'),
 ('"Set Up"', '"Configura"'),
 ('"{action} {name} Stream"', '"{action}: retransmissió de {name}"'),
 ('"Canvas (100%)"', '"Llenç (100%)"'),
 ('"Status Bar"', '"Barra d’estat"'),
 ('"Source"', '"Font"'),
],
'crates/litscast-rune/src/client.rs': [
 ('"Paired with {}"', '"Aparellat amb {}"'),
 ('"{} stream"', '"retransmissió {}"'),
 ('"Your {what}"', '"La teva {what}"'),
 ('"{name} audio stopped in take {} at {:.1} s: {}"', '"L’àudio de {name} s’ha aturat a la presa {} als {:.1} s: {}"'),
],
'crates/litscast-rune/src/controls.rs': [
 ('"Take {take} at {:.1} s"', '"Presa {take} als {:.1} s"'),
],
'crates/litscast-rune/src/controls/camera.rs': [
 ('Camera::Stopping => "Stopping",', 'Camera::Stopping => "Aturant…",'),
 ('format!("{name} · {w} × {h} at {fps} fps")', 'format!("{name} · {w} × {h} a {fps} fps")'),
 ('"Sending to {name}"', '"Enviant a {name}"'),
 ('"{} sent · {} repeated · {} dropped"', '"{} enviats · {} repetits · {} perduts"'),
 ('counted(x.frames_sent, "frame")', 'counted(x.frames_sent, "fotograma")'),
 ('"Automatic Quality paused live frames before the first picture."', '"La qualitat automàtica ha pausat els fotogrames en directe abans de la primera imatge."'),
 ('"Automatic Quality is holding the last picture to protect the recording."', '"La qualitat automàtica manté l’última imatge per protegir la gravació."'),
 ('"Automatic Quality reduced the camera to {fps} fps to protect the recording."', '"La qualitat automàtica ha baixat la càmera a {fps} fps per protegir la gravació."'),
 ('"Stop the camera to change its output."', '"Atura la càmera per canviar-ne la sortida."'),
 ('"Copy Command"', '"Copia l’ordre"'),
 ('"Command copied."', '"Ordre copiada."'),
 ('"Output size"', '"Mida de sortida"'),
],
'crates/litscast-rune/src/controls/readouts.rs': [
 ('"Split into a new take"', '"Parteix en una presa nova"'),
],
'crates/litscast-rune/src/controls/transition.rs': [
 ('"In use"', '"En ús"'),
 ('"Use a track matte"', '"Usa una màscara de pista"'),
],
'crates/litscast-rune/src/cues.rs': [
 ('"Cue failed: {}. {}"', '"La pauta ha fallat: {}. {}"'),
 ('"Cue: {}"', '"Pauta: {}"'),
 ('"Cue skipped: {}. {}"', '"Pauta omesa: {}. {}"'),
 ('"when the countdown ends"', '"quan s’acabi el compte enrere"'),
 ('" if {} is on air"', '" si {} és a l’aire"'),
 ('"Not started"', '"No iniciada"'),
 ('"Cancel: {}"', '"Cancel·la: {}"'),
 ('if held { "Release" } else { "Hold" }', 'if held { "Allibera" } else { "Retén" }'),
 ('"Release the cues"', '"Allibera les pautes"'),
 ('"Hold the cues"', '"Retén les pautes"'),
 ('"Let the waiting cues fire again"', '"Deixa que les pautes en espera es tornin a executar"'),
 ('"Nothing fires until you release"', '"No s’executa res fins que no les alliberis"'),
 ('"Open a setup to add a cue."', '"Obre una configuració per afegir una pauta."'),
 ('"Enter minutes, up to 1440."', '"Escriu els minuts, fins a 1440."'),
 ('"Enter a time like 20:00."', '"Escriu una hora com 20:00."'),
 ('"Add Cue"', '"Afegeix una pauta"'),
 ('"Cancel"', '"Cancel·la"'),
],
'crates/litscast-rune/src/daemon.rs': [
 ('"the engine isn\'t reachable"', '"no s’ha pogut arribar al motor"'),
 ('"litscastd was stopped for an update"', '"litscastd es va aturar per una actualització"'),
 ('"Too many slow calls are already waiting on litscastd"', '"Massa crides lentes esperant litscastd"'),
 ('"Couldn\'t start call thread: {error}"', '"No s’ha pogut iniciar el fil de crides: {error}"'),
 ('"Can\'t reach litscastd: {error:#}"', '"No es pot arribar a litscastd: {error:#}"'),
 ('"Lost the connection to litscastd"', '"S’ha perdut la connexió amb litscastd"'),
 ('"To update it to {} {}, quit and reopen Litscast."', '"Per actualitzar-lo a {} {}, tanca i torna a obrir Litscast."'),
 ('"Engine update waiting"', '"Actualització del motor en espera"'),
 ('"Engine version differs"', '"La versió del motor és diferent"'),
 ('"litscastd closed the connection"', '"litscastd ha tancat la connexió"'),
 ('"Litscast updates it to {} {}."', '"Litscast l’actualitzarà a {} {}."'),
 ('"Litscast’s engine ({}) is still {}. {next}"', '"El motor de Litscast ({}) encara és {}. {next}"'),
 ('" You can also choose Developer › Restart Engine."', '" També pots triar Desenvolupador › Reinicia el motor."'),
],
'crates/litscast-rune/src/desktop/quit.rs': [
 ('format!(\n                                    "Recording finished with errors: {}",', 'format!(\n                                    "La gravació ha acabat amb errors: {}",'),
 ('errors[0].starts_with("Recording finished with errors:")', 'errors[0].starts_with("La gravació ha acabat amb errors:")'),
 ('"You’re recording"', '"Estàs gravant"'),
 ('"Keep Recording"', '"Continua gravant"'),
 ('"You’re recording and streaming"', '"Estàs gravant i retransmetent"'),
 ('"Keep Both Going"', '"Continua amb totes dues"'),
 ('"You’re streaming"', '"Estàs retransmetent"'),
 ('"Keep Streaming"', '"Continua retransmetent"'),
 ('"Close Litscast?"', '"Tancar Litscast?"'),
 ('"Still stopping…"', '"Encara s’està aturant…"'),
 ('"Stay Open"', '"Continua obert"'),
 ('"Close Window Anyway"', '"Tanca la finestra igualment"'),
 ('"Stopping…"', '"Aturant…"'),
 ('"Stop and Quit"', '"Atura i tanca"'),
 ('"The update installs when Litscast closes. If you keep going, the engine updates after you stop it."', '"L’actualització s’instal·la quan es tanqui Litscast. Si continues, el motor s’actualitzarà després que l’aturis."'),
 ('"If you keep going, reopen Litscast to stop the engine."', '"Si continues, torna a obrir Litscast per aturar el motor."'),
],
'crates/litscast-rune/src/remote.rs': [
 ('"This Mac"', '"Aquest ordinador"'),
],
'crates/litscast-rune/src/remote/access.rs': [
 ('"{}:{:02} left"', '"Queden {}:{:02}"'),
],
'crates/litscast-rune/src/settings/stream.rs': [
 ('"Audio bitrate (kb/s)"', '"Taxa de bits d’àudio (kb/s)"'),
],
'crates/litscast-rune/src/settings/video.rs': [
 ('"{name} has its own layout here. Remove that layout before removing this canvas."', '"{name} té la seva pròpia disposició aquí. Elimina aquella disposició abans d’eliminar aquest llenç."'),
 ('"Stop active outputs before removing this canvas."', '"Atura les sortides actives abans d’eliminar aquest llenç."'),
],
'crates/litscast-rune/src/sources/create.rs': [
 ('"Enter a Twitch channel, like twitch.tv/name."', '"Escriu un canal de Twitch, com twitch.tv/nom."'),
],
'crates/litscast-rune/src/properties.rs': [
 ('Some("Reset Transform")', 'Some("Restaura la transformació")'),
],
}

for path, reps in R.items():
    t = open(path, encoding='utf-8').read()
    n = 0
    for old, new in reps:
        if old in t:
            n += t.count(old)
            t = t.replace(old, new)
        else:
            print('MISS', path, old[:70])
    open(path, 'w', encoding='utf-8').write(t)
    print(path, n)
