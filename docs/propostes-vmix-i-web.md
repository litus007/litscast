# Propostes: mode central (estil vMix) i pàgina web de càmeres remotes

Aquest document estudia dues idees grans i proposa un camí per fases. No és
codi fet: descriu què ja hi ha al repositori, què falta i quant esforç demana.

## 1. Mode central estil vMix

vMix és una central audiovisual: diverses pantalles alhora, entrades de càmera
i de xarxa, canvis de càmera programats, barreja d'àudio, keyers i sortides
múltiples. La idea és un botó que passi Litscast del mode senzill a un mode
professional amb aquestes eines.

### Què ja tenim

- **Diverses pantalles i sortides:** `[[canvases]]` i `vertical` ja donen
  diversos llenços amb escena, retransmissió, gravació i repetició propis, i
  cada llenç pot seguir l'escena principal.
- **Mode estudi i multivisió:** el motor ja dibuixa l'escena de previsualització
  del mode estudi i els feeds de les escenes per a la multivisió i els
  projectors (`crates/litscast-engine/src/record/scene_feeds.rs`).
- **Canvis programats:** les `cues` ja tenen condicions temporals
  (`after_seconds`, `at`, `countdown_ends`), condició `only_if_scene`,
  disparadors (`stream_live`, `recording_started`, `scene_on_air`,
  `bitrate_below`) i accions d'escena, àudio, gravació, emissió, repetició i
  captura. És la base per programar canvis de càmera.
- **Entrades externes:** la font `stream` rep SRT, RTMP/RTMPS i WHIP amb un
  programa extern, amb so i reconnexió. El transport SRT ja està provat.
- **Control:** obs-websocket (el mateix que fan servir Stream Deck i eines
  externes), API, MCP, control remot i l'app d'Android com a control.
- **Àudio i imatge:** filtres d'àudio professionals, keying i filtres de
  vídeo, transicions configuráveis.

### Què falta per assemblar-se a vMix

1. **Interfície de central:** una vista de treball amb programa i
   previsualització grans, multivisió, botons de font/escena, faders d'àudio i
   transicions a mà. Avui les peces existeixen al motor, però la interfície
   no les reuneix en una única pantalla de realització.
2. **Llista de reproducció de canvis de càmera:** una programació amb diverses
   entrades (hora o durada, escena o font, transició) que es pugui aturar,
   repetir i editar. Les cues actuals són properes, però falten una vista de
   llista i accions encadenades.
3. **Entrades de xarxa natives:** rebre diverses càmeres SRT/RTMP alhora ja es
   pot fer amb una font `stream` per càmera; falta una manera còmoda de
   gestionar-les (llista, estat, previsualització) i, si es vol baixa latència
   de navegador, un servidor WHIP/WebRTC propi (vegeu la proposta 2).
4. **Sortides múltiples simultànies:** els llenços extra ja estan fets; falta
   poder enviar cada llenç a una destinació diferent amb una vista única i
   gravar/retransmetre combinacions.
5. **Neteja professional:** encara no hi ha NDI, ni una barra de títols amb
   plantilles, ni un mesclador de so amb busos separats (monitoratge ja hi és
   en part). Es poden afegir després, sense canviar el nucli.

### Proposta per fases

- **Fase A (rendiment alt, risc baix): «Mode central» a la interfície.** Un
  botó a la barra superior activa una vista de realització amb multivisió,
  programa/previsualització, escenes i àudio grans, i dreceres. Reutilitza el
  motor i l'API actuals; no cal un segon motor. És la feina principal i es pot
  fer en una o dues tandes.
- **Fase B (rendiment alt, risc mitjà): programador de càmeres.** Ampliar les
  cues amb una vista de llista/calendari de canvis i un botó «executar
  programa»; aprofitar les condicions temporals i els disparadors actuals.
- **Fase C: entrades i sortides múltiples.** Panell de fonts de xarxa amb
  estat, assignació de llenços a destinacions i, si cal, servidor WHIP local.

**Recomanació:** fer primer la Fase A i la Fase B. Dona el 80 % de la sensació
de central professional amb el motor actual i sense afegir protocols nous.
L'NDI i el servidor WebRTC són projectes grans a part.

## 2. Pàgina web pròpia per a càmeres remotes (reaprofitant OBS Ninja)

> **Estat (prototip fet):** ja hi ha l'ordre `litscast remote-camera`, que
> obre un servidor local amb la mascara de Litscast i genera l'enllaç de
> l'invitat. Vegeu «Prototip fet» al final d'aquesta secció.

La idea és una pàgina web de Litscast que una persona obre al navegador del
mòbil o de l'ordinador, prem «Comparteix la càmera» i la imatge i el so entren
al directe com una font més, sense instal·lar cap app.

### Decisió recomanada: fer servir OBS Ninja amb una mascara pròpia

En lloc de construir un servidor WebRTC i una pàgina de dins, es pot
**reutilitzar OBS Ninja** (el seu servei i el seu codi obert) com a transport
de càmera remotes i posar-hi al davant una **mascara visual pròpia de Litscast**:
una pàgina de configuració completa amb els colors, el llenguatge i els camps
de Litscast, sense ensenyar cap marca ni pantalla d'OBS Ninja.

Això estalvia la part més difícil i costosa (WebRTC, senyalització, STUN/TURN
i manteniment del navegador) i aprofita una cosa que ja funciona.

Com es faria:

1. **Pàgina pròpia dins de Litscast:** una pantalla (a l'app d'escriptori o
   una pàgina servida per Litscast) amb els ajustos de la càmera remota:
   nom de l'invitat, qualitat, càmera o micròfon, contrasenya de la sala i
   botó per copiar l'enllaç. Aquesta pantalla genera o obre la sala d'OBS Ninja
   per sota, però l'usuari només veu la interfície de Litscast.
2. **Invitació sense marca d'OBS Ninja:** l'enllaç que rep l'invitat pot obrir
   la pàgina de Litscast, que incrusta el navegador de càmera d'OBS Ninja dins
   d'un marc propi (o el redirigeix a una còpia allotjada per nosaltres) amb la
   capçalera, els botons i els avisos de Litscast. Cal comprovar les condicions
   del servei públic i, si cal, allotjar nosaltres mateixos la part web d'OBS
   Ninja; la llicència i els crèdits s'han de respectar igualment.
3. **Entrada al directe:** el senyal d'OBS Ninja s'afegeix a Litscast com una
   font més. Com que ja hi ha font `browser`, es pot mostrar la vista de
   l'invitat en una escena; si cal so separat i més qualitat, es pot rebre amb
   la font `stream` (WHIP/RTMP/SRT) que ja existeix.
4. **Control des del panell de Litscast:** silenciar, amagar, canviar de càmera
   i treure l'invitat sense sortir de Litscast.

### Què ja tenim i què falta

- La font `browser` ja mostra pàgines web dins d'una escena i la font `stream`
  ja rep WHIP/RTMP/SRT amb ffmpeg extern. Això cobreix l'entrada del senyal.
- Falta la pantalla de configuració pròpia, la generació d'enllaços i la
  integració amb les sales d'OBS Ninja (les seves adreces i paràmetres).
- OBS Ninja té una part allotjada gratuïta i codi per autoallotjar-lo. Si es
  fa servir el servei públic, cal revisar límits, disponibilitat i condicions;
  per a un ús professional es recomana una instància pròpia o un acord clar.
- Per internet calen HTTPS i STUN/TURN; OBS Ninja ja els resol si es fa servir
  el seu servei, i és la feina que ens estalviem.

### Proposta per fases

- **Fase 1 (recomanada):** pantalla pròpia de configuració + enllaç d'invitació
  amb la mascara de Litscast + entrada de la càmera com a font `browser` o
  `stream`. Funciona sobre OBS Ninja i no demana escriure cap protocol nou.
- **Fase 2:** control complet des de Litscast (sala d'espera, silenciar,
  expulsar, diverses càmeres) i automatitzar la creació de sales.
- **Fase 3 (opcional):** si es vol independència total del servei públic,
  allotjar la part web i el TURN d'OBS Ninja en infraestructura pròpia.

**Recomanació:** seguir aquest camí. Reutilitzar OBS Ninja amb una mascara
pròpia és molt més ràpid i segur que fer un servidor WebRTC des de zero, i
permet tenir una experiència 100 % Litscast per a l'usuari.


### Prototip fet (fase 1, base)

L'ordre `litscast remote-camera` obre un servidor local (per defecte
`http://127.0.0.1:8787`) amb quatre pàgines pròpies de Litscast, en català i
amb els colors de Litscast, que fan servir OBS Ninja per sota:

- `/` — **configuració de la sala:** nom de l'invitat, qualitat (1080p, 720p o
  360p), adreça pública, sala i contrasenya generades a l'atzar, enllaç
  d'invitació, adreça per a la font Navegador i vista prèvia sense so.
- `/join?...` — **invitació de l'invitat:** la seva pàgina pròpia, amb el nom
  de l'invitat, els botons «Comença a compartir», «Atura i tanca», i els
  interruptors propis «Micròfon» i «Càmera» (fan servir l'API d'iframe per
  silenciar o aturar la seva càmera). El navegador d'OBS Ninja s'incrusta amb
  la interfície tancada (`cleanoutput`, `hideheader`, `noheader`,
  `transparent`) i sense cap text d'OBS Ninja a la pàgina.
- `/view?...` — **vista per a Litscast:** només el vídeo de l'invitat, pensada
  per afegir-la com a font `browser` a una escena. Amb `preview=1` silencia el
  so perquè la vista prèvia de l'operador no faci acoblament.
- `/health` i una pàgina 404 pròpia.

Ordre d'ús:

```text
litscast remote-camera --port 8787
litscast remote-camera --port 8787 --public-url https://el-meu-tunel.example
litscast remote-camera --vdo https://el-meu-obs-ninja.example
```

**HTTPS per a l'invitat:** per defecte l'adreça pública és
`http://127.0.0.1:8787` i només funciona en aquest ordinador. Per convidar un
mòbil o un altre ordinador cal una adreça HTTPS que arribi al servidor local
(per exemple un túnel com Cloudflare Tunnel o ngrok) passada amb
`--public-url https://...`. Amb `http://192.168.x.x` el navegador de l'invitat
no dona accés a càmera ni micròfon: OBS Ninja falla amb
`navigator.mediaDevices not found` perquè no és un context segur. L'adreça de
la font Navegador i la vista prèvia fan servir sempre `location.origin`
(`http://127.0.0.1:8787` si obres la configuració des d'aquest ordinador), de
manera que la font Navegador de Litscast funciona en local sense túnel.

La pàgina de configuració copia l'enllaç de l'invitat (amb `--public-url`) i
l'adreça de la font Navegador (amb `location.origin`). La font `browser` de
Litscast carrega aquesta adreça i el vídeo apareix a l'escena quan l'invitat
comparteix la càmera. Si l'adreça pública és local, la pàgina avisa que cal un
túnel HTTPS; si és HTTP no local, avisa que el navegador bloquejarà càmera i
micròfon.

**Com funciona amb OBS Ninja de veritat:**

- L'enllaç de l'invitat obre `/join?...`, que incrusta OBS Ninja amb
  `push=<sala>&room=<sala>&password=<pw>&consent&autostart&webcam` i la
  interfície tancada. Sense `autostart&webcam`, OBS Ninja es queda a la
  pantalla «Join Room with Camera / Screenshare with Room».
- La vista `/view?...` incrusta OBS Ninja amb
  `view=<sala>&room=<sala>&password=<pw>&solo&cleanoutput&hideheader&noheader&transparent`
  (i `noaudio` si és la vista prèvia). `room` és obligatori: si falta, el
  visor no rep el vídeo d'un invitat que publica dins d'una sala.
- La pàgina `/` té un iframe ocult de director d'OBS Ninja
  (`director=<sala>&password=<pw>&cleanoutput...`) i, en paral·lel, l'API
  local `/api/command` + `/api/status` + `/api/room`. Els botons envien
  l'ordre a OBS Ninja amb `postMessage` (`{action:'mic'|'camera'|'hangup',
  target:<sala>, value}`) i també a la pàgina `/join`, que actualitza la seva
  màscara. Així el silenciament i l'aturada de càmera són ordres reals del
  director d'OBS Ninja, no només un canvi visual.

**Fase 2 (controls de l'amfitrió, feta a la màscara):** la pàgina `/` té una
secció «Controls de l'amfitrió» amb el botó per silenciar o activar el
micròfon, el botó per aturar o activar la càmera i el botó per expulsar
l'invitat. Quan l'invitat comparteix, la seva pàgina `/join` informa cada
0,8 s de l'estat al servidor local (`/api/room`) i rep les ordres de
l'amfitrió; l'amfitrió consulta l'estat a `/api/status` i envia ordres amb
`POST /api/command`. Les ordres es guarden per sala i només s'accepten amb la
contrasenya de la sala. Si l'amfitrió expulsa l'invitat, la pàgina de
l'invitat atura la càmera, tanca el marc d'OBS Ninja i ja no deixa tornar a
compartir en aquella sala.

**Provat de veritat (Chrome headless amb càmera i micròfon falsos, OBS Ninja
real, 30/12/2026):**

- Invitat a `/join`: OBS Ninja publica a la sala; estat
  «Connectat amb Litscast. La càmera s'està enviant.» i pista de vídeo
  1920×1080 en directe.
- Silenciar: la pista d'àudio de l'invitat passa a `enabled:false`; les dues
  màscares mostren «Micròfon silenciat». Activar-la torna a `enabled:true`.
- Aturar càmera: la pista de vídeo passa a `enabled:false`; les màscares
  mostren «Càmera: aturada». Activar-la torna a `enabled:true`.
- Expulsar: l'amfitrió mostra «Has expulsat l'invitat…», l'invitat mostra
  «Has estat expulsat per l'amfitrió.», el botó de començar queda desactivat,
  el marc passa a `about:blank` i la pista deixa d'existir.
- Vista `/view` (i vista prèvia): el visor d'OBS Ninja rep el vídeo real de
  l'invitat (element `<video>` amb pista de vídeo en directe).

També s'ha provat al programa natiu (Litscast 0.0.17 portable, Windows):
Afegir font → Browser amb l'adreça de `/view` mostra el vídeo de l'invitat a
l'escena; amb «Control audio» activat, la font apareix al mesclador amb nivell
de so. La càmera i el micròfon eren els falsos de Chrome (patró verd amb hora);
no s'ha provat amb una càmera física real ni amb un mòbil per HTTPS.

**Què està integrat i què no:** el programa natiu 0.0.17 **no** té encara cap
pantalla ni botó de càmera remota: els controls d'amfitrió viuen a la pàgina
`/` que serveix `litscast remote-camera`, i al programa natiu només cal afegir
la font Browser amb l'adreça de `/view`. La màscara no és cap web externa: el
mateix CLI la serveix en local. Per a un invitat fora d'aquest ordinador cal
exposar aquest servidor amb HTTPS (túnel o servidor amb certificat); la web
estàtica de Vercel no substitueix aquesta màscara dinàmica ni l'API local.

**Integració nativa amb VDO.Ninja directe (30/12/2026):** la pantalla
nativa «Eines → Control de càmeres externes…» ja no necessita el servidor
local ni cap túnel. Quan s'obre, crea la sala i la contrasenya, i els enllaços
apunten directament a `https://vdo.ninja/`: l'enllaç de l'invitat (`?room=…`),
la sala de control (`?director=…`) i la font Navegador automàtica (`?scene=0`).
La sala de control s'obre amb el botó «Obre la sala de control» en una finestra
pròpia de Litscast (amb WebView2) i té totes les opcions de la web de VDO.Ninja. El servidor local `litscast remote-camera` i la
seva màscara amb túnel HTTPS es mantenen com a opció avançada per a qui vulgui
una pàgina pròpia i el seu propi túnel.

**WebGL en fred (web):** `website/public/boot.js` ara reintenta sol fins a 2
vegades quan l'arrencada WebGL falla per `WebGL2 shader compilation timed out`
(o per un `runegpufallback` no aturat), amb comptador a `sessionStorage`
(`litscast:webgl-retry`). Comprovat amb un perfil nou de Chrome amb GPU: el
primer intent va donar «Slow connection» i als ~61 s el timeout de shaders; la
pàgina va mostrar «Recuperant la vista», es va recarregar sola i va quedar
llesta ~4 s després (uns 82 s en total), sense quedar-se a «Preview
unavailable».
