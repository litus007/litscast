# Començament

Litscast grava i retransmet com OBS, a partir d'escenes de pantalles, finestres,
càmeres, micròfons, imatges, text i pàgines web, i també desa cada font en un
fitxer propi (gravació ISO) amb un sol rellotge. L'aplicació, l'ordre `litscast`
i els agents d'IA per MCP controlen el mateix motor, `litscastd`.

De moment la versió d'escriptori és per a Windows x64. Per a Android, vegeu
l'[aplicació](android.md).

## Instal·lació

Descarrega l'últim `Litscast-…-windows-x64-setup.exe` de
[Versions](https://github.com/anomalyco/litscast/releases) i executa'l.
L'instal·lador encara no està signat: SmartScreen mostra un avís, tria **Més
informació** i **Executa igualment**. Necessites Windows 11 o 10 de 64 bits.

La primera vegada que graves, Windows demana accés a la càmera, al micròfon i a
la captura de pantalla. `litscast permissions` mostra què està concedit i què
has de fer per a la resta.

Vols compilar des del codi? Vegeu
[CONTRIBUTING.md](../.github/CONTRIBUTING.md).

## La primera configuració

Sense cap configuració encara, l'aplicació ofereix tres inicis:

- **Comença amb aquest PC** crea escenes a partir dels teus dispositius:
  «Pantalla + Càmera» (la càmera a un racó), «Càmera» i «Pantalla», gravant el
  programa i un fitxer ISO de la pantalla i de la càmera, amb el teu micròfon i
  l'àudio d'escriptori a la mescla.
- **Importa des d'OBS** llegeix una col·lecció d'escenes d'OBS (Col·lecció
  d'escenes → Exporta, o els fitxers de
  `%APPDATA%\obs-studio\basic\scenes`) i llista tot el que no s'ha pogut
  traslladar.
- **Obre una configuració** carrega un fitxer de configuració de Litscast
  (`.toml` o `.json`).

El mateix des de la línia d'ordres:

```sh
litscast permissions                       # què està concedit i què fer si no
litscast devices                           # pantalles, finestres, càmeres, micròfons, sortides
litscast setup init --apply                # o --camera NOM --microphone NOM --layout side_by_side ...
litscast setup import-obs "My Scenes" -o my.toml && litscast apply --revision 0 my.toml
```

La configuració viva es desa com una **col·lecció d'escenes** (escenes, fonts,
transicions, mida del llenç) i un **perfil** (freqüència de fotogrames,
gravació, retransmissió, àudio), com a OBS, a la carpeta de dades de Litscast
(cada un amb la seva versió anterior com a `.bak`), així que hi és la propera
vegada. Guarda'n diversos i canvia'ls des dels menús **Perfil** i **Col·lecció
d'escenes** (Nou, Duplica, Canvia el nom i Elimina actuen sobre el que està en
ús; Importa afegeix un d'exportat, un fitxer de configuració sencer o el d'OBS;
Exporta escriu el que està en ús; la llista de sota canvia), o des de la línia
d'ordres:

```sh
litscast collection list                   # i `litscast profile list`
litscast collection new "Gaming" --switch  # una escena buida; o `duplicate ID NOM`
litscast profile switch streaming          # es rebutja mentre graves o retransmets
litscast collection import --obs "My Scenes" --obs-profile "My Profile"
litscast profile export default -o studio.toml   # `import` l'afegeix a un altre PC
```

Un `setup.toml` d'una versió anterior s'incorpora una vegada com a col·lecció i
perfil «default» (una còpia va a `setup/backups/`) i es deixa tal com era.

## Gravació

Prem **Inicia la gravació** (o `litscast start`, i `litscast stop`). Cada
gravació té la seva pròpia carpeta de projecte dins la carpeta d'enregistraments
de la configuració (`~/Videos/Litscast` per a una configuració feta amb
«Comença amb aquest PC»), anomenada `2026-10-12 09-30-00 Untitled`, que conté
cada presa d'aquella gravació (un `split` afegeix una presa a la mateixa
carpeta):

- `2026-10-12 09-30-00.mov`: el programa, el que mostren les escenes;
- `SCREEN-….mov`, `CAMERA-….mov`: cada font ISO a la seva pròpia resolució,
  amb el micròfon;
- `2026-10-12 09-30-00.session.json`: el manifest, amb on comença cada fitxer
  al rellotge compartit, cada canvi d'escena i cada marca.

Els fragments de vídeo complets poden sobreviure a un error; vegeu les
limitacions de recuperació més avall. Un tall de llum no està cobert: els
fitxers no es forcen al disc, així que es pot perdre més que l'últim fragment.

`litscast stop` només demana que s'aturi la gravació i retorna de seguida; els
fitxers encara s'estan acabant. Fins que ho estiguin, `litscast status` diu
finalizing (`finalizing: true` a `--json`) i un nou `start` es rebutja;
després `last` (o `last_error`) i l'esdeveniment `stopped` donen el resultat.
`litscast stop --wait` espera i imprimeix l'informe (MCP:
`request_stop_recording` i `stop_recording`).
Si després d'una actualització encara s'executa un motor antic, la CLI i
l'aplicació tornen al seu Stop que espera la finalització. Llavors la CLI
retorna l'informe completat (també a `--json`), no un acusament de recepció;
els errors de gravació encara fan fallar l'ordre.

`litscast split` inicia una presa nova sense aturar res;
`litscast marker "intro feta"` marca un moment. `litscast project list` mostra
els projectes i `litscast project rename <id> "Rust talk"` nomena un cop
s'ha aturat (la carpeta esdevé `2026-10-12 09-30-00 Rust talk`; els manifests
continuen trobant els seus fitxers).

`litscast pause` i `litscast resume` mantenen la mateixa presa i els mateixos
fitxers. El tram en pausa s'elimina del programa i de cada ISO, inclòs el seu
àudio; la retransmissió i la previsualització continuen. `litscast status --json`
informa de `live.paused`, `live.paused_seconds` i `live.elapsed_seconds` gravat
(sense comptar les pauses). Totes dues ordres suporten `--json`; MCP exposa
`pause_recording` i `resume_recording`. Els observadors reben
`recording_paused` en qualsevol dels dos canvis.

Una marca durant una pausa cau al cap de reproducció congelat de la gravació.
Reprèn abans de dividir; aturar mentre està en pausa finalitza els fitxers
existents.

Els talls comparteixen una frontera exacta de fotograma o mostra entre tots els
fitxers: el pas més petit que comparteixen la freqüència de fotogrames de cada
fitxer i l'àudio de 48 kHz. Pausa i reprèn retornen després d'aquesta frontera
i del punt de control del manifest. Les accions de drecera es posen en cua i
s'executen en ordre. L'àudio fa un fundit cap al silenci i des del silenci en
5 ms a la unió per evitar clics.

Per editar una presa, exporta-la al teu editor:
`litscast project export-nle <take> --format fcpxml` (Final Cut Pro),
`xmeml` (Premiere Pro; afegeix `--app resolve` per a Resolve) o `otio`
(OpenTimelineIO). El projecte posa cada font ISO a la seva pròpia pista sota el
programa i apunta als fitxers propis de la presa; no es codifica ni es copia res.

La qualitat de gravació per defecte és **alta**. Tria `low`, `medium`, `high`,
`very_high` o `incredible`, o continua fent servir una qualitat numèrica d'1 a
100. Vegeu [codificadors de gravació](recording.md) per a ajustos.

## Retransmissió

La retransmissió envia el programa a Twitch, YouTube, Facebook, Kick o
qualsevol servidor RTMP o RTMPS. La clau de retransmissió es guarda al clauer
de Windows; mai no s'escriu en una configuració ni es mostra enlloc.

```sh
litscast stream key set                    # enganxa la clau i prem Enter
litscast apply --revision N --patch '{"stream": {"service": "twitch"}}'
litscast stream start                      # i `litscast stream stop`
litscast stream status
```

`litscast template apply stream-starter` crea primer les escenes per a una
retransmissió: iniciant, en directe, càmera, pausa i final, amb el xat de
Twitch si el vols ([streaming.md](streaming.md)).

### Retransmetre a diverses plataformes alhora (multichannel)

Pots enviar el mateix programa a Twitch, YouTube o altres destins al mateix
temps. A Configuració › Retransmissió, fes clic a **Afegeix un destí** i tria
el servei; cada destí té la seva clau i pot tenir el seu bitrate o resolució.
En prémer **Inicia la retransmissió** s'engeguen tots els destins activats.

Per ordre:

```sh
litscast stream destination add twitch
litscast stream key set --destination twitch
litscast stream destination add youtube
litscast stream destination set --destination main --enabled false   # opcional
litscast stream start
litscast stream status          # estat de cada destí
```

Els llenços addicionals (per exemple el vertical 9:16) també tenen els seus
propis destins i es retransmeten alhora que el principal.

**TikTok:** es fa servir el servei **Personalitzat** amb l'adreça i la clau que
dona TikTok LIVE Studio o el LIVE Center. Per emetre en vertical, posa-hi el
destí del llenç 9:16 (1080×1920). TikTok recomana 4000–6000 kb/s. Vegeu
[streaming.md](streaming.md#tiktok) per al detall.

Vegeu [streaming.md](streaming.md) per a serveis, bitrates i com es comporta
amb una connexió dolenta.

## Mode estudi, escenes i fonts

Les tecles numèriques canvien d'escena. **Estudi** mostra una previsualització
al costat del programa: edita la previsualització i després posa-la en antena
amb **Pren** i la transició triada. Arrossega les fonts al llenç per moure-les
(Alt retalla, Ctrl ignora l'ajustament); l'inspector de la dreta té la posició
exacta, l'ajust, el retall, la fusió, els filtres i els ajustos.

## Agents

Connecta un agent d'IA amb una ordre:

```sh
litscast mcp install opencode    # o claude, cursor, codex
```

Després demana-li el que vulguis. Vegeu [Deixa que un agent d'IA controli
Litscast](agents.md). Totes les ordres també accepten `--json`, per a scripts.

## Per anar més enllà

- [Referència de configuració](setup-reference.md): cada camp d'un fitxer de
  configuració.
- [Referència de la CLI](cli.md): cada ordre i opció.
- [Escenes com a codi](scenes.md): disseny, dades en directe i animacions per
  fotogrames clau.
- [Connectors](plugins.md): connectors de procés i WebAssembly.

## Quan alguna cosa va malament

- `litscast doctor` comprova permisos, codificadors, dispositius i el disc.
- `litscast status` mostra el motor en directe, l'estat de cada font i
  qualsevol error; `litscast watch` imprimeix els esdeveniments a mesura que
  passen.
- El registre del motor és a la carpeta de dades de Litscast
  (`litscastd.log`).