# -*- coding: utf-8 -*-
"""Traduccions al català (6a tanda): espectacles, indicadors, transicions i propietats."""
R = {
'crates/litscast-rune/src/shows.rs': [
 ('"Each part is a video of its own, after an outage of more than 90 seconds."', '"Cada part és un vídeo propi, després d’una caiguda de més de 90 segons."'),
 ('"Chapter times after the outage may be about {gap:.0} s late if the service removed the gap."', '"Els temps dels capítols després de la caiguda podrien arribar uns {gap:.0} s tard si el servei ha tret la pausa."'),
 ('"{} dropped"', '"{} perduts"'),
 ('"{name} was off for {:.0} s"', '"{name} ha estat aturat {:.0} s"'),
 ('"{name} went off and didn’t come back"', '"{name} es va aturar i no ha tornat"'),
 ('"Selected show"', '"Espectacle seleccionat"'),
 ('"Still going"', '"Encara en marxa"'),
 ('"Cut off: the engine stopped before it ended"', '"Tallat: el motor es va aturar abans d’acabar"'),
 ('"Time in Each Scene"', '"Temps a cada escena"'),
 ('"{} times"', '"{} vegades"'),
 ('"Not in this one"', '"No hi és en aquest"'),
 ('"Dropped Frames and Outages"', '"Fotogrames perduts i caigudes"'),
 ('line("", "None", "")', 'line("", "Cap", "")'),
 ('"Warnings"', '"Avisos"'),
 ('"Try Again"', '"Torna-ho a provar"'),
 ('"No shows yet. Each stream or recording is kept here."', '"Encara no hi ha espectacles. Cada retransmissió o gravació es desa aquí."'),
 ('"Copy Chapters"', '"Copia els capítols"'),
 ('"Close"', '"Tanca"'),
 ('"Markers"', '"Marcadors"'),
],
'crates/litscast-rune/src/controls/readouts.rs': [
 ('"{fps:.2} of {target} fps · {} {} missed since startup"', '"{fps:.2} de {target} fps · {} {} perduts des de l’inici"'),
 ('"{} dropped ({} recording, {} stream)"', '"{} perduts ({} gravació, {} retransmissió)"'),
 ('"{} dropped"', '"{} perduts"'),
 ('"{} dropped in this take · {} dropped by the stream"', '"{} perduts en aquesta presa · {} perduts per la retransmissió"'),
 ('"{path} · {n} ISO file{}"', '"{path} · {n} fitxer{} ISO"'),
 ('"Recording paused · {} excluded"', '"Gravació en pausa · {} exclosos"'),
 ('"Recording to {}"', '"Gravant a {}"'),
 ('"Streaming{target} for {}"', '"Retransmetent{target} des de fa {}"'),
 ('"{} recording files ended early"', '"{} fitxers de gravació han acabat abans d’hora"'),
 ('"{} stopped"', '"{} aturat"'),
 ('"Automatic Quality · {}"', '"Qualitat automàtica · {}"'),
 ('"{} rec · {} stream dropped"', '"{} gravació · {} retransmissió perduts"'),
 ('"{} dropped ({pct:.1}%)"', '"{} perduts ({pct:.1}%)"'),
 ('"Dropped frames"', '"Fotogrames perduts"'),
 ('"Streaming bitrate"', '"Taxa de la retransmissió"'),
 ('"Recording write rate"', '"Velocitat d’escriptura de la gravació"'),
 ('"Free space on the recording disk"', '"Espai lliure al disc de gravació"'),
 ('"This computer"', '"Aquest ordinador"'),
 ('"Show in folder"', '"Mostra a la carpeta"'),
 ('"Couldn’t show the file: {e}"', '"No s’ha pogut mostrar el fitxer: {e}"'),
 ('"Copy path on engine"', '"Copia la ruta al motor"'),
 ('"audio gap"', '"forat d’àudio"'),
 ('"The memory limit shortened the replay. Lower its bitrate or increase its memory limit."', '"El límit de memòria ha escurçat la repetició. Baixa’n la taxa de bits o apuja’n el límit de memòria."'),
 ('"Finishing recording files…"', '"Acabant els fitxers de gravació…"'),
 ('"Marker name"', '"Nom del marcador"'),
 ('"Written and flushed through {:.1} s"', '"Escrit i bolcat fins a {:.1} s"'),
 ('"{} sent · {} dropped ({:.1}%)"', '"{} enviats · {} perduts ({:.1}%)"'),
 ('"{name} stopped: {why}. {}"', '"{name} aturat: {why}. {}"'),
],
'crates/litscast-rune/src/controls/transition.rs': [
 ('"Enter a duration from 1 to 10,000 ms."', '"Introdueix una durada de l’1 al 10.000 ms."'),
 ('"A stinger lasts as long as its video"', '"La transició stinger dura el que dura el vídeo"'),
 ('"Scene Transition"', '"Transició d’escenes"'),
 ('"Choose a stinger video."', '"Tria un vídeo stinger."'),
 ('"The transition changed elsewhere. Reopen its properties to edit the new settings."', '"La transició ha canviat en un altre lloc. Torna a obrir-ne les propietats per editar els ajustos nous."'),
 ('"Couldn’t set the transition."', '"No s’ha pogut establir la transició."'),
 ('"Choose file"', '"Tria un fitxer"'),
 ('"Stinger video"', '"Vídeo stinger"'),
 ('"Ease in and out"', '"Suau a l’inici i al final"'),
 ('"Slide the next scene over the current one"', '"Llisca l’escena següent sobre l’actual"'),
 ('"Leave blank to use the pattern"', '"Deixa-ho buit per usar el patró"'),
 ('"Show bright areas first"', '"Mostra primer les zones clares"'),
 ('"Video path on the engine"', '"Ruta del vídeo al motor"'),
 ('"Halfway through the video"', '"A meitat del vídeo"'),
 ('"This transition has no additional properties."', '"Aquesta transició no té propietats addicionals."'),
],
'crates/litscast-rune/src/properties.rs': [
 ('"Select a scene item to edit its transform."', '"Selecciona un element de l’escena per editar-ne la transformació."'),
 ('"This source is no longer in the setup."', '"Aquesta font ja no és a la configuració."'),
 ('"This source changed elsewhere. Revert to reload its settings."', '"Aquesta font ha canviat en un altre lloc. Reverteix per tornar a carregar-ne els ajustos."'),
 ('"Reconnect to the engine to apply changes."', '"Torna a connectar amb el motor per aplicar els canvis."'),
 ('"Cleared this browser source’s audio settings and routes."', '"S’han netejat els ajustos d’àudio i les rutes d’aquesta font de navegador."'),
 ('"Choose a screen or window to start capture."', '"Tria una pantalla o una finestra per iniciar la captura."'),
 ('"Source unavailable"', '"Font no disponible"'),
 ('"Waiting for video…"', '"Esperant el vídeo…"'),
 ('"Edit Transform"', '"Edita la transformació"'),
 ('"Source settings"', '"Ajustos de la font"'),
 ('"Refresh devices"', '"Actualitza els dispositius"'),
 ('"Reset Filter"', '"Restaura el filtre"'),
 ('"Apply"', '"Aplica"'),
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
            print('MISS', path, old[:60])
    open(path, 'w', encoding='utf-8').write(t)
    print(path, n)
