# Pla de millores potents de Litscast

Aquest document ordena les dotze propostes en fases i diu què ja existeix al
codi. Les funcions grans no es poden fer totes en una sola tanda: algunes
necessiten un model d'IA, transport de vídeo per xarxa o serveis externs.

## Ja implementat (no cal refer-ho)

- **Repetició instantània i clips (2).** `crates/litscast-engine/src/replay/`,
  `replay_start`, `replay_stop`, `replay_save` i `replay_status`. Funciona per
  al programa principal i per a cada altre llenç (vertical inclòs), amb botó a
  la interfície i dreceres.
- **Gravació multiformat (7).** `[vertical]` i `[[canvases]]`: cada llenç té
  mida, escena, retransmissió, gravació i repetició pròpies, i pot seguir
  l'escena principal (`follow_main`). La disposició vertical per defecte ja
  encaixa la imatge principal.
- **Àudio professional (6).** Filtres `noise_gate`, `noise_suppression`,
  `compressor` (amb canal lateral), `limiter`, `expander`,
  `upward_compressor`, `equalizer`, `gain` i `invert_polarity`; monitoratge
  per dispositiu i alertes d'àudio (`mic_watch`). Falta una mescla de
  monitoratge separada de la mescla d'emissió.
- **Control remot (9).** Servidor remot amb emparellament, claus i descoberta
  a la xarxa local (`litscast-remote`, `litscast-discovery`,
  `crates/litscast-daemon/src/remote.rs`) i accés des de la interfície.
- **Automatització bàsica (10).** `cues` amb condicions temporals
  (`after_seconds`, `at`, `countdown_ends`), filtre `only_if_scene` i accions
  d'escena, àudio, gravació, emissió, repetició i captura. Falta disparar per
  esdeveniments i per mètriques.
- **Diagnòstic preventiu (12).** `doctor`, `tune` (prova de codificadors),
  `optimize` (probador de pujada i configuració recomanada), governador amb
  historial i mesura de CPU/GPU per font i destí.

## Fases pendents

### Fase 1: automatització per esdeveniments i projectes portables

- Afegir a `CueWhen` disparadors com `stream_started`, `recording_started`,
  `scene_on_air` i `bitrate_below`, i accions noves com `cover.off` i
  `stream.start` amb confirmació.
- Exportar i importar un projecte portable en zip: escena, perfil, filtres,
  dreceres i mitjans amb rutes relatives, més una comprovació d'assets que
  falten.
- Afegir una mescla de monitoratge independent (el que sent l'operador).

**Estat (fet en part):**

- Fets tots els disparadors: `stream_live`, `recording_started`,
  `scene_on_air` i `bitrate_below` (aquest dispara quan una retransmissió en
  directe envia menys de N kb/s de vídeo i àudio, passats 5 segons des de
  l'inici). `scene_on_air` només per API.
- Fets `library_export` i `library_import_zip`: zip amb `manifest.json` i
  `assets/`, rutes reescrites en importar, i avís de fitxers que falten.
  Accessible amb `litscast collection export --bundle -o PROJECTE.zip` i
  `litscast collection import PROJECTE.zip` (també des de `profile`).
- Fetes les accions `cover.off` i `streaming.start`: la segona necessita
  `confirm: true` a la pauta perquè una persona confirmi que el directe pot
  començar sense ella.
- Feta la mescla de monitoratge independent: `monitor_gain_db` i
  `monitor_muted` a `AudioSetup`, amb controls a Configuració → Àudio.

### Fase 2: subtítols i accessibilitat amb IA local

- Integrar un motor de reconeixement de veu local (Whisper quantitzat) com a
  procés separat, amb model opcional descarregat per l'usuari.
- Font de text `subtitle` alimentada pel transcriptor, amb estils i retard
  ajustable.
- Detecció de silenci per tallar el micròfon i capítols automàtics al gravat.

**Estat (fet en part):**

- Feta la font `subtitle`: llegeix el text d'una clau de dades (per defecte
  `subtitle`), amb els mateixos estils que una font de text (lletra, mida,
  contorn, ombra, fons, alineació...) i `delay_ms` (0 a 10000 ms) per
  endarrerir cada subtítol nou. Es pot afegir des de la interfície (Subtitles)
  i des de la llista de tipus de font.
- Fet el procés transcriptor local: `transcribe_start`, `transcribe_stop` i
  `transcribe_status` (CLI: `litscast transcribe start -- PROGRAMA ARGS...`).
  Litscast executa un programa extern a part (per exemple una compilació local
  de Whisper), li passa la mescla del programa per l'entrada estàndard com a
  PCM de 16 kHz, mono i 16 bits, i cada línia que el programa escriu a la
  sortida estàndard es desa a la clau de dades dels subtítols. Les línies
  d'error del programa queden com a `last_error`. El programa pot rebre el
  model que l'usuari descarregui com a argument. Només s'inicia des de
  l'ordinador del motor i mentre el motor està en marxa; en aturar-lo
  s'esborra el subtítol.
- El text també s'hi pot posar a mà amb `litscast data set subtitle "..."`
  (o MCP `set_data`) i es treu esborrant la clau.
- Provat amb un programa real (`crates/litscast-daemon/examples/caption_helper.rs`):
  el test `transcribe::tests::live_engine_audio_reaches_a_real_program_and_its_caption_clears_on_stop`
  (`cargo +nightly build -p litscast-daemon --example caption_helper` i després
  `cargo +nightly test -p litscast-daemon transcribe:: -- --ignored`) arrenca el
  motor amb una font `tone`, el transcriptor rep l'àudio del motor, el subtítol
  s'actualitza dues vegades i s'esborra en aturar-lo. El test va trobar dos
  errors, ja arreglats: el flux d'àudio del transcriptor ja no necessita la
  imatge del programa ni la GPU, i els fils d'una sessió aturada ja no esborren
  el subtítol ni marquen aturada la sessió següent.
- Per tallar el micròfon quan no hi ha veu ja hi ha el filtre `noise_gate`, i
  els capítols automàtics del gravat surten de `show_chapters` (escenes i
  marcadors).
- Fet l'adaptador `scripts/whisper-captions.py`: recull l'àudio del
  transcriptor en trossos de 5 segons (ajustable amb `--chunk`), els passa a
  `whisper-cli` en un WAV temporal i treu les marques de temps de les seves
  línies; cada text queda com una línia de subtítol. Els arguments després de
  `--` van a `whisper-cli`. Provat amb un `whisper-cli` simulat
  (`scripts/tests/whisper_captions.py`, passa); falta provar-lo amb una
  compilació real de whisper.cpp i un model, que aquí no hi són.

### Fase 3: estudi virtual

- Segmentació de persona per GPU (model local) com a filtre `background`:
  substituir el fons, desenfocar-lo o retallar.
- Enquadrament automàtic per a càmeres i per al llenç vertical.
- Detecció de cares per centrar el retall vertical.

**Estat (fet en part):**

- Fet el filtre `background` a la GPU: modes `blur`, `color` i `cutout`.
  La màscara de persona compara cada píxel amb el color de les vores de la
  imatge (les cantonades i el centre de dalt); encara no fa servir cap model
  local. Desenfoca el fons amb 12 mostres, el canvia de color o el fa
  transparent. Provat amb tests de GPU (`background_filter_*`).
- Fet el filtre `auto_frame`: retalla i fa zoom cap a la cara (troba la pell
  amb un reixat de 4 per 4, llegint les proporcions de color i no la
  lluentor, així que compta la pell fosca i la clara); si no troba cap cara,
  deixa la imatge sencera sense retallar. Serveix per a càmeres i per al
  retall vertical. Provat amb tests de GPU
  (`auto_frame_filter_centres_the_picture_on_the_face`, amb pell fosca i
  clara, i `auto_frame_filter_keeps_the_whole_picture_when_it_finds_no_face`).
- Falta un model local de segmentació de persona i una detecció de cares
  millor que el color de la pell; el filtre `background` i `auto_frame` ja
  són la base per connectar-los.

### Fase 4: ingesta remota i multiestudi

- Font `stream` per rebre SRT/RTMP/WHIP amb reconnexió i búfer de baixa
  latència.
- Sincronització d'escenes, fonts i so entre dos Litscast de la mateixa xarxa
  (protocol sobre WebSocket/QUIC, amb un ordinador com a mestre).
- Retransmissió conjunta de diversos estudis.

**Estat (fet en part):**

- Feta la font `stream` del setup (`kind = "stream"`): rep SRT, RTMP o WHIP
  amb un programa extern (`ffmpeg` per defecte) que escriu fotogrames RGBA
  crus per la seva sortida estàndard. Uri:
  `url` (el protocol surt de l'inici: `srt://`, `rtmp://` o `rtmps://`,
  `http://` o `https://` per a WHIP), `command`, `args` (amb `{url}`), `width`,
  `height`, `fps`, `reconnect_seconds` (1 a 60, per defecte 2), `buffer_ms`
  (0 a 2000, per defecte 200), `receive_audio` (fals per defecte) i
  `audio_channels` (1 o 2, per defecte 2). Amb `receive_audio = true` el
  programa també escriu el so al seu error estàndard com a PCM de 16 bits
  amb signe, 48000 Hz (a `pipe:2`, per exemple amb `-f s16le -ar 48000 -ac 2
  pipe:2`). També es pot fer servir a `litscast record stream:srt://...`.
- Provada la font `stream` amb ffmpeg 6.1.1 real i SRT local (`srt://`):
  vídeo de 300 fotogrames sense pèrdues, reconnexió després d'aturar
  l'emissor (es recupera i continua gravant) i so (to de 440 Hz gravat al
  programa; comprovat amb ffprobe). No s'ha provat contra servidors SRT,
  RTMP o WHIP externs.
- El motor obre la font `stream` a `litscast_engine::source` (`stream_source`):
  executa el programa, llegeix els fotogrames RGBA i en mostra sempre el més
  nou; si el programa s'atura, el torna a executar seguint la reconnexió.
- Fet el nucli de recepció a `litscast_engine::stream_input`: la programació
  de reconnexió (`Reconnect`: el temps d'espera es duplica a cada fallada
  fins a 30 s i es reinicia quan el flux torna) i el búfer de baixa latència
  (`LowLatencyBuffer`: descarta els fotogrames més vells que `buffer_ms` i
  quan es llegeix salta al fotograma més nou que ja toca) i l'estat de la
  recepció (`Ingest`: connectant, en directe o esperant per reconnectar;
  en caure buida el búfer i quan passa l'espera torna a provar). Provat amb
  tests.
- Fet el transport per ffmpeg extern (SRT, RTMP/RTMPS i WHIP) amb vídeo i
  so; provat amb ffmpeg real i SRT. Els altres protocols no s'han provat
  contra un servidor extern.
- Feta la sincronització d'escenes, fonts i so entre dos Litscast de la
  mateixa xarxa: `litscast studio follow --master HOST:PORT --password ...`
  segueix el mestre pel seu servidor obs-websocket (canvis d'escena,
  visibilitat de fonts i silenci/volum de les fonts de so) i reconnecta sol.
  El mestre només ha de tenir `litscast websocket enable --bind 0.0.0.0`.
- Feta la retransmissió conjunta de diversos estudis: cada estudi envia el
  seu programa al mestre amb SRT i el mestre el rep com a font `stream` amb
  `receive_audio = true`, el barreja a una escena i el retransmet a les seves
  destinacions (vegeu `docs/multiestudi.md`).

### Fase 5: publicació a xarxes

- Exportació d'un clip amb títol, descripció i etiquetes.
- Connexions OAuth per a YouTube, TikTok i Twitch Clips; pujada en segon pla
  amb cua i reintents.
- Calendari de publicacions i estat de cada pujada.

**Estat (acabada):**

- Feta l'exportació d'un clip amb metadades: `replay_save` accepta `title`,
  `description` i `tags` (a la CLI: `--title`, `--description`, `--tag`) i
  escriu un fitxer `Replay <data> <hora>.clip.json` al costat del clip, amb
  el títol, la descripció, les etiquetes, el nom del fitxer i l'hora del
  desat. Sense metadades no s'escriu cap fitxer. El clip no canvia.
- Feta la cua de publicació: `litscast publish connect`, `add`, `list`,
  `run` (pujada en segon pla amb fins a 3 reintents) i `calendar`.
  Connexions OAuth per a YouTube, TikTok i Twitch: YouTube i Twitch fan el
  flux OAuth de codi de dispositiu amb `--client-id` (i `--client-secret` a
  YouTube); TikTok accepta un testimoni amb `--token` (o `--client-id` i
  `--client-secret` per refrescar-lo).
- **Tokens OAuth automàtics:** abans de cada pujada, si el token caduca en
  menys d'un minut o ja ha caducat, `publish` el renova amb el `refresh_token`
  i desa el token nou. Si la pujada encara respon 401, renova una vegada i
  torna-ho a provar. YouTube, Twitch i TikTok tenen el seu punt de renovació;
  si falta el `refresh_token` o el `client_id`, l'error ho diu i demana tornar
  a connectar el compte.
- La pujada a YouTube i TikTok està feta; Twitch Clips no accepta pujar clips
  desats i la cua ho indica clarament. La renovació de tokens té tests amb un
  servidor HTTP local: token caducat es renova abans de pujar, un 401 renova i
  reintenta, i el token nou es desa a `connections.json`. No s'ha provat amb
  comptes reals perquè calen aplicacions OAuth registrades.
- Propostes de futur (mode vMix i pàgina web de càmeres remotes) a
  `docs/propostes-vmix-i-web.md`.

## Ordre recomanat

1. Fase 1 (baix risc, reutilitza el motor i el protocol actuals).
2. Fase 3 (impacte visual alt; només cal un model local i un filtre GPU).
3. Fase 2 (subtítols; procés separat per no aturar el directe).
4. Fase 4 (transport de xarxa; la part més gran i amb més proves).
5. Fase 5 (depèn de serveis externs i de les seves condicions d'ús).
