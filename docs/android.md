# Litscast per a Android

L'aplicació d'Android és dins la carpeta `android/` del repositori. Està feta
amb Java natiu i RootEncoder 2.8.2 (MediaCodec H.264/AAC + RTMP/RTMPS).

## Funcions

L'aplicació té dues modalitats, triades amb els botons de dalt:

- **Directe IRL:** pantalla neta per retransmetre des del mòbil. La
  previsualització ocupa la part de dalt amb només una etiqueta d'estat
  discreta; els ajustos estan plegats al botó «Ajustos» per no omplir la
  pantalla. Inclou:
  - Retransmetre la càmera (selfie o del darrere, amb botó per girar-la) o la
    pantalla del mòbil amb `MediaProjection` i micròfon o so del sistema
    (Android 10 o més). El directe va directe al canal RTMP (Twitch, YouTube o
    el servidor propi); no cal cap ordinador.
  - **Càmera dual:** a «Ajustos» es pot activar «Càmera dual» per mostrar la
    càmera del darrere en gran i la selfie en petit a dalt a la dreta dins del
    mateix directe. Depèn que el mòbil pugui obrir les dues càmeres alhora; si
    no es pot obrir la segona, l'app avisa amb un missatge i continua amb la
    càmera principal.
  - Retransmissió a Twitch, YouTube o qualsevol servidor RTMP/RTMPS.
  - Qualitat configurable: 1280×720, bits per segon i fotogrames per segon,
    desats entre sessions, amb perfils ràpids (Senzill i Vertical a 60 fps,
    Alta 60 a 8000 kb/s i 60 fps, i Estalvi a 24 fps i 1800 kb/s). L’app
    consulta el maquinari i limita els fps al màxim real de la càmera activa
    (del darrere o frontal); en un mòbil que no arriba a 60 fps, avisa i usa el
    màxim (per exemple, 30 fps). En girar a la frontal, aplica el límit d’eixa
    càmera i reconnecta si els fps canvien, perquè no caigui a 15 fps en mòbils
    on la del darrere arriba a 60. En mode càmera, un perfil es pot canviar amb
    el directe en marxa: l’app rearrenca la càmera amb la qualitat nova i es
    reconnecta tota sola.
  - **Vertical automàtic:** amb l’opció activada, en tombar el mòbil el
    directe de càmera passa sol a 720×1280 (9:16) i torna a 1280×720 en
    posar-lo apaïsat. El directe es reconnecta tot sol; l’usuari no l’ha
    d’aturar ni tornar a iniciar. La previsualització té la mateixa proporció
    que el directe i, en horitzontal, els controls queden al costat.
  - **Reconnexió automàtica:** si el servidor tanca la connexió o la xarxa
    cau, l’app ho torna a provar sola cada 1, 2, 3, 4 i 5 segons mentre el
    directe estigui actiu. Si la clau no és correcta, s’atura i avisa. També
    es reconnecta sola en canviar de perfil o de posició.
  - **Mode estalvi:** baixa a 24 fps i 1800 kb/s per fer servir menys CPU i
    dades.
  - **Xat del directe:** el botó «Xat» obre un panell amb el xat incrustat. Pots
    escriure el nom d'un canal de Twitch (obre el xat públic del canal) o una
    URL de xat (per exemple el xat d'un directe de YouTube). El canal es desa.
  - Servei en primer pla amb notificació i botó per aturar la retransmissió.
- **Control del PC:** enllaça el mòbil amb el directe del teu PC a la mateixa
  xarxa pel servidor obs-websocket de Litscast i controla'l a distància. Permet
  canviar d'escena, iniciar o aturar el directe i la gravació, silenciar
  micròfons i activar el mode estudi o fer-ne la transició. Si el PC deixa de
  respondre, l'aplicació avisa i es reconnecta tota sola; el botó «Reintenta
  ara» ho torna a provar a l'instant sense tornar a escriure la contrasenya.
- Interfície fosca d'escenari blau-carbó amb color amb significat: ambre per
  a la marca i l'acció principal, verd per al directe, vermell per aturar o
  gravar i blau per a connectant o informació. L'estat de l'emissió és sempre
  visible en pla sota la previsualització (a punt, connectant, reconnectant,
  en directe o problema, amb el següent pas), amb el temps de sessió, la
  sortida real en kb/s i l'objectiu. Si encara no hi ha destí, una targeta
  ho diu i porta a Ajustos amb el camp enfocat; els ajustos van numerats
  (què emetre, destí, qualitat) i sota el botó principal hi ha un resum del
  destí, la font i la qualitat sense mostrar mai la clau.
- L'adreça RTMP (que porta la clau) i la contrasenya del PC es desen xifrades
  amb AES-GCM i clau a l'Android Keystore; els valors antics en clar es migren
  i s'esborren sols. Els camps van emmascarats amb Mostra/Amaga, l'app avisa
  si el destí és `rtmp://` sense xifrar i no fa còpia de seguretat de les
  dades (`allowBackup="false"`). Denegar el permís de notificacions no
  impedeix emetre.
- Proves fetes a un POCO F1 amb Android 15: perfils, canvi de perfil en directe,
  gir vertical/apaïsat amb reconnexió automàtica i recuperació després de perdre
  el servidor RTMP. Aquest model exposa com a màxim 30 fps a les dues càmeres
  amb Camera2 (darrere i frontal; les seues ranures de 60 fps són privades del
  fabricant); l’app demana el perfil i el maquinari el limita a 30 fps, i el
  flux real surt a 30. També s’ha provat el gir a la frontal i el retorn a la
  del darrere amb el directe en marxa: el flux es manté a 30 fps (30–31
  paquets de vídeo per segon), la càmera activa canvia de debò (ID 0/1 a
  `dumpsys media.camera`) i, en rotar amb la frontal activa, la reconnexió
  continua amb la frontal a 30 fps. Pendent provar un mòbil on la del darrere
  arribe a 60 i la frontal a 30 per veure la baixada automàtica en girar, la
  càmera dual i la captura de pantalla. La prova real de 60 fps queda pendent
  en un mòbil que expose eixa ranura.
- «Control del PC» provat contra el motor de Litscast per obs-websocket: el
  mòbil es connecta, llegeix l’escena, inicia i atura el directe, inicia i atura
  la gravació i silencia el micròfon; el motor reflecteix cada canvi (estat
  `live`/`offline`, gravació en marxa, micròfon silenciat).
- Interfície en català.

## Compilar

Cal Android SDK (API 36) i JDK 17 o més. Obre la carpeta `android/` amb Android
Studio o executa:

```sh
cd android
./gradlew assembleDebug
```

L'APK queda a `android/app/build/outputs/apk/debug/app-debug.apk`.

## Instal·lar i provar

1. Connecta el mòbil amb depuració USB o usa un emulador amb càmera.
2. Executa `adb install -r android/app/build/outputs/apk/debug/app-debug.apk`.
3. Obre Litscast, tria «Directe IRL», prem «Ajustos» per triar Pantalla o
   Càmera i escriu l'adreça RTMP amb la clau; després prem «Inicia la
   retransmissió». Per veure el xat, prem «Xat» i escriu el canal de Twitch o
   la URL del xat.
4. Accepta els permisos de càmera, micròfon, notificacions i captura de
   pantalla quan Android els demani.

## Control del PC

La modalitat «Control del PC» necessita que Litscast escolti a la xarxa local. A l'ordinador:

```sh
litscast websocket enable --bind 0.0.0.0
```

El primer cop dona una contrasenya que es mostra una sola vegada. Al mòbil,
obre la pestanya «Control del PC», escriu l'adreça de l'ordinador, el port (4455 de
fàbrica) i la contrasenya, i prem «Connecta».

Si el PC no contesta durant 10 segons, l'aplicació mostra l'avís «El PC no
respon. Es reconnecta automàticament…», espera 2 segons i ho torna a provar
(la espera es duplica fins a 15 segons si falla més vegades). El botó
«Reintenta ara» ho prova de seguida. La contrasenya es desa i no cal tornar-la
a escriure; per cancel·lar els intents, prem «Desconnecta».

El servidor obs-websocket exposa qui pot intentar la contrasenya i els seus
clients controlen la gravació i el directe. Fes servir només la xarxa local de
confiança i atura'l amb `litscast websocket disable` quan no el necessitis.

## Pendent

- Gravació local MP4 al mòbil (el botó encara no hi és).
- El xat incrustat fa servir la pàgina web pública del xat (Twitch o una URL
  que hi enllacis); no llegeix el xat amb un compte propi ni permet enviar-hi
  missatges des de l'aplicació.
- La càmera dual depèn del maquinari del mòbil (alguns models no permeten
  obrir les càmeres frontal i del darrere al mateix temps) i s'ha de provar en
  cada model. Quan falla, l'app mostra un avís i continua només amb la càmera
  principal.
- Provar en mòbils reals de diferents fabricants; les càmeres i la captura
  d'àudio intern varien segons el dispositiu.