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
litscast remote-camera --port 8787 --public-url http://192.168.0.10:8787
litscast remote-camera --vdo https://el-meu-obs-ninja.example
```

La pàgina de configuració copia l'enllaç de l'invitat i l'adreça de la font
Navegador. La font `browser` de Litscast ja pot carregar aquesta adreça; el
vídeo apareix a l'escena quan l'invitat comparteix la càmera. Si l'adreça
pública és `localhost` o `127.0.0.1`, la pàgina avisa que el mòbil no la podrà
obrir i que cal posar la IP local o un túnel HTTPS.

**Fase 2 (controls de l'amfitrió, feta a la màscara):** la pàgina `/` té una
secció «Controls de l'amfitrió» amb el botó per silenciar o activar el
micròfon, el botó per aturar o activar la càmera i el botó per expulsar
l'invitat. Quan l'invitat comparteix, la seva pàgina `/join` informa cada
0,8 s de l'estat al servidor local (`/api/room`) i rep les ordres de
l'amfitrió; l'amfitrió consulta l'estat a `/api/status` i envia ordres amb
`POST /api/command`. Les ordres es guarden per sala i només s'accepten amb la
contrasenya de la sala. Si l'amfitrió expulsa l'invitat, la pàgina de
l'invitat atura la càmera i ja no deixa tornar a compartir en aquella sala.

Provat amb tests locals (`cargo test -p litscast-cli remote_camera::tests`):
generació d'adreces amb la interfície tancada, pàgines amb la mascara de
Litscast sense text visible d'OBS Ninja, servidor amb les rutes i el 404, i
ordres de l'amfitrió (micròfon, càmera i expulsió) que arriben a la pàgina de
l'invitat, estat de l'invitat i contrasenya incorrecta. També s'ha comprovat
que el JavaScript de les tres pàgines és vàlid amb `node --check`. Falta
provar-ho amb un invitat real i un servei d'OBS Ninja real, i amb HTTPS si
l'invitat és fora de la xarxa local (caldrà un túnel o allotjar la mascara en
un servidor amb certificat). Els botons envien ordres a la pàgina de
l'invitat, que al seu torn parla amb el navegador d'OBS Ninja incrustat; no
s'ha provat encara que OBS Ninja apliqui el silenciament i l'aturada de
càmera remots amb un invitat real.
