// Litscast skin for the VDO.Ninja control room.
//
// VDO.Ninja is kept as-is inside the window, but its branding, help/legal
// links and stock theme are hidden. A Litscast header and the same dark
// palette as the main app are added on top, so the room looks like part of
// Litscast while every VDO.Ninja control keeps working.
(() => {
  const STYLE = `
html.litscast-masked, html.litscast-masked body {
  background: #080808 !important;
  background-image: none !important;
  color: #f5f5f5 !important;
  font-family: "Hubot Sans", "Mona Sans", "Segoe UI", system-ui, sans-serif !important;
}
html.litscast-masked * { scrollbar-color: #2a2a2a #141414 !important; }
html.litscast-masked #header {
  display: flex !important;
  align-items: center !important;
  box-sizing: border-box !important;
  width: 100% !important;
  height: 48px !important;
  min-height: 48px !important;
  padding: 0 14px !important;
  margin: 0 !important;
  background: #141414 !important;
  border-bottom: 1px solid #242424 !important;
  backdrop-filter: none !important;
  -webkit-backdrop-filter: none !important;
  color: #f5f5f5 !important;
  z-index: 1000 !important;
}
html.litscast-masked #header > *:not(#litscast-bar) { display: none !important; }
html.litscast-masked #litscast-bar {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  min-width: 0;
  height: 100%;
  color: #f5f5f5;
  font-size: 13px;
  font-weight: 400;
}
html.litscast-masked #litscast-bar .lc-mark {
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  border-radius: 6px;
  background: #f2c14e;
  color: #1a1408;
  font-size: 13px;
  font-weight: 700;
  line-height: 1;
}
html.litscast-masked #litscast-bar .lc-brand { font-weight: 600; letter-spacing: .01em; }
html.litscast-masked #litscast-bar .lc-sep {
  width: 1px;
  height: 18px;
  background: #2a2a2a;
  margin: 0 2px;
}
html.litscast-masked #litscast-bar .lc-title { color: #bbbbbb; }
html.litscast-masked #litscast-bar .lc-spacer { flex: 1; }
html.litscast-masked #litscast-bar .lc-room { color: #bbbbbb; white-space: nowrap; }
html.litscast-masked #litscast-bar .lc-room code {
  color: #f2c14e;
  background: #1e1e1e;
  border: 1px solid #2a2a2a;
  border-radius: 4px;
  padding: 2px 6px;
  font-family: "Martian Mono", Consolas, monospace;
  font-size: 11px;
}
html.litscast-masked #litscast-bar .lc-btn {
  height: 26px;
  padding: 0 10px;
  border-radius: 5px;
  border: 1px solid #2a2a2a;
  background: #1e1e1e;
  color: #f5f5f5;
  font: inherit;
  cursor: pointer;
}
html.litscast-masked #litscast-bar .lc-btn:hover { background: #2a2a2a; }
#litscast-qr {
  position: fixed;
  inset: 0;
  z-index: 100000;
  display: none;
  align-items: center;
  justify-content: center;
  background: rgba(0, 0, 0, .68);
  font-family: "Hubot Sans", "Mona Sans", "Segoe UI", system-ui, sans-serif;
}
#litscast-qr.open { display: flex; }
#litscast-qr .lc-qr-card {
  width: min(360px, calc(100vw - 40px));
  box-sizing: border-box;
  padding: 18px;
  border: 1px solid #2a2a2a;
  border-radius: 10px;
  background: #141414;
  color: #f5f5f5;
  text-align: center;
}
#litscast-qr .lc-qr-title { font-size: 14px; font-weight: 600; margin-bottom: 12px; }
#litscast-qr img {
  width: 240px;
  height: 240px;
  max-width: 100%;
  background: #ffffff;
  border-radius: 6px;
  padding: 8px;
  box-sizing: border-box;
}
#litscast-qr .lc-qr-url {
  margin: 10px 0;
  padding: 7px 8px;
  border: 1px solid #2a2a2a;
  border-radius: 5px;
  background: #0b0b0b;
  color: #f2c14e;
  font-family: "Martian Mono", Consolas, monospace;
  font-size: 10.5px;
  word-break: break-all;
  user-select: all;
}
#litscast-qr .lc-qr-actions {
  display: flex;
  gap: 8px;
  justify-content: center;
  margin-top: 12px;
}
#litscast-qr .lc-qr-actions button {
  height: 28px;
  padding: 0 12px;
  border: 1px solid #2a2a2a;
  border-radius: 5px;
  background: #1e1e1e;
  color: #f5f5f5;
  font: inherit;
  font-size: 12px;
  cursor: pointer;
}
#litscast-qr .lc-qr-actions button:hover { background: #2a2a2a; }

html.litscast-masked #roomnotes2,
html.litscast-masked #help_directors_room,
html.litscast-masked #miniTaskBar,
html.litscast-masked #legal,
html.litscast-masked #credits,
html.litscast-masked #qos { display: none !important; }

html.litscast-masked #directorlayout {
  background: transparent !important;
  color: #f5f5f5 !important;
}
html.litscast-masked #roomHeader {
  background: #141414 !important;
  border: 1px solid #242424 !important;
  border-radius: 6px !important;
  color: #bbbbbb !important;
  padding: 8px 12px !important;
  margin: 10px 10px 4px !important;
  box-sizing: border-box !important;
}
html.litscast-masked #roomHeader .hideLinksClass { color: #bbbbbb !important; }
html.litscast-masked #directorLinksButton {
  color: #f5f5f5 !important;
  font-size: 12px !important;
  font-weight: 600 !important;
  letter-spacing: .04em !important;
}
html.litscast-masked #guestFeeds {
  background-color: #141414 !important;
  border: 1px solid #242424 !important;
  border-radius: 6px !important;
  backdrop-filter: none !important;
  -webkit-backdrop-filter: none !important;
  box-shadow: none !important;
}
html.litscast-masked .hideLinksClass {
  background-color: transparent !important;
  backdrop-filter: none !important;
  -webkit-backdrop-filter: none !important;
  box-shadow: none !important;
  border: 0 !important;
}
html.litscast-masked .directorContainer {
  background: #141414 !important;
  border: 1px solid #242424 !important;
  border-radius: 6px !important;
  filter: none !important;
  box-shadow: none !important;
  box-sizing: border-box !important;
}
html.litscast-masked .directorBlock { background: transparent !important; }
html.litscast-masked .directorBlock h2,
html.litscast-masked .directorContainer h2 {
  color: #f5f5f5 !important;
  font-size: 12px !important;
  font-weight: 600 !important;
  letter-spacing: .05em !important;
  text-transform: uppercase !important;
}
html.litscast-masked .directorContainer span,
html.litscast-masked .directorContainer label,
html.litscast-masked .directorContainer p { color: #bbbbbb !important; }
html.litscast-masked .directorContainer a.grabLinks,
html.litscast-masked .directorContainer .grabLinks {
  background: #0b0b0b !important;
  color: #f2c14e !important;
  border: 1px solid #242424 !important;
  border-radius: 4px !important;
  padding: 8px 10px !important;
  font-family: "Martian Mono", Consolas, monospace !important;
  font-size: 11px !important;
  display: block !important;
  overflow: hidden !important;
  text-overflow: ellipsis !important;
}
html.litscast-masked .directorContainer button,
html.litscast-masked #directorlayout button,
html.litscast-masked #joinRequestPanel button {
  background: #1e1e1e !important;
  color: #f5f5f5 !important;
  border: 1px solid #2a2a2a !important;
  border-radius: 5px !important;
  box-shadow: none !important;
  font-family: inherit !important;
  font-size: 12px !important;
  cursor: pointer !important;
}
html.litscast-masked .directorContainer button:hover,
html.litscast-masked #directorlayout button:hover { background: #2a2a2a !important; }
html.litscast-masked .directorContainer a,
html.litscast-masked #directorlayout a { color: #f2c14e !important; }

html.litscast-masked .vidcon {
  background: #0b0b0b !important;
  background-color: #0b0b0b !important;
  border: 1px solid #242424 !important;
  border-radius: 6px !important;
  overflow: hidden !important;
  color: #f5f5f5 !important;
}
html.litscast-masked .vidcon .guestLabel,
html.litscast-masked .vidcon span { color: #f5f5f5 !important; }
html.litscast-masked .vidcon > .las,
html.litscast-masked .directorsgrid .vidcon > .las {
  background-color: #1e1e1e !important;
  color: #555555 !important;
}

html.litscast-masked #controlButtons,
html.litscast-masked #subControlButtons {
  background: #141414 !important;
  border: 1px solid #242424 !important;
  border-radius: 10px !important;
  padding: 5px 8px !important;
  bottom: 14px !important;
  box-shadow: 0 10px 28px rgba(0, 0, 0, .45) !important;
}
html.litscast-masked #controlButtons .float,
html.litscast-masked #subControlButtons .float,
html.litscast-masked #closedList_connectUsers {
  background: #1e1e1e !important;
  border: 1px solid #2a2a2a !important;
  border-radius: 7px !important;
  color: #f5f5f5 !important;
  box-shadow: none !important;
}
html.litscast-masked #controlButtons .float:hover,
html.litscast-masked #subControlButtons .float:hover { background: #2a2a2a !important; }
html.litscast-masked #controlButtons .float.red { background: #ff4d43 !important; }
html.litscast-masked #controlButtons .float.green { background: #3dcb63 !important; }
html.litscast-masked #controlButtons i,
html.litscast-masked #subControlButtons i { color: #f5f5f5 !important; }

html.litscast-masked #chatModule {
  background: #141414 !important;
  border: 1px solid #242424 !important;
  border-radius: 8px !important;
  color: #f5f5f5 !important;
  overflow: hidden !important;
}
html.litscast-masked .chat-header {
  background: #1a1a1a !important;
  border-bottom: 1px solid #242424 !important;
  color: #f5f5f5 !important;
}
html.litscast-masked #chatBody { background: #0b0b0b !important; color: #f5f5f5 !important; }
html.litscast-masked #chatInput {
  background: #1e1e1e !important;
  border: 1px solid #2a2a2a !important;
  border-radius: 5px !important;
  color: #f5f5f5 !important;
}
html.litscast-masked .inMessage { background: #1e1e1e !important; color: #f5f5f5 !important; }
html.litscast-masked .outMessage { background: #28251b !important; color: #f5f5f5 !important; }

html.litscast-masked input[type="text"],
html.litscast-masked input[type="password"],
html.litscast-masked input[type="number"],
html.litscast-masked select,
html.litscast-masked textarea {
  background: #0b0b0b !important;
  color: #f5f5f5 !important;
  border: 1px solid #2a2a2a !important;
  border-radius: 5px !important;
}
html.litscast-masked input:focus,
html.litscast-masked select:focus,
html.litscast-masked textarea:focus {
  outline: none !important;
  border-color: #f2c14e !important;
}
html.litscast-masked .slider,
html.litscast-masked input:checked + .slider { background-color: #f2c14e !important; }
html.litscast-masked .slider:before { background-color: #1a1408 !important; }
html.litscast-masked #joinRequestPanel,
html.litscast-masked .promptModal,
html.litscast-masked .popup-message {
  background: #141414 !important;
  border: 1px solid #242424 !important;
  border-radius: 8px !important;
  color: #f5f5f5 !important;
}
`;
  // Catalan translation of the VDO.Ninja control room labels. Only visible
  // text and short attributes are translated; URLs, code and input values
  // are left alone so VDO.Ninja keeps working.
  const CA = {
    "your name": "El teu nom",
    "name": "Nom",
    "room name": "Nom de la sala",
    "room": "Sala",
    "password": "Contrasenya",
    "invite": "Convida",
    "invite guests": "CONVIDA CONVIDATS",
    "invite guest": "Convida un convidat",
    "guest link": "Enllaç per a convidats",
    "guest links": "Enllaços per a convidats",
    "copy": "Copia",
    "copy link": "Copia l’enllaç",
    "copied": "Copiat",
    "copied!": "Copiat!",
    "director": "Control",
    "director room": "Sala de control",
    "director's room": "Sala de control",
    "director's console": "Consola de control",
    "control room": "Sala de control",
    "chat": "Xat",
    "send": "Envia",
    "settings": "Configuració",
    "help": "Ajuda",
    "hide": "Amaga",
    "show": "Mostra",
    "close": "Tanca",
    "open": "Obre",
    "cancel": "Cancel·la",
    "save": "Desa",
    "delete": "Elimina",
    "remove": "Elimina",
    "add": "Afegeix",
    "yes": "Sí",
    "no": "No",
    "ok": "D’acord",
    "apply": "Aplica",
    "reset": "Reinicia",
    "mute": "Silencia",
    "unmute": "Activa el so",
    "mute all": "Silencia-ho tot",
    "unmute all": "Activa-ho tot",
    "muted": "Silenciat",
    "camera": "Càmera",
    "cameras": "Càmeres",
    "microphone": "Micròfon",
    "microphone ": "Micròfon",
    "mic": "Micròfon",
    "audio": "Àudio",
    "video": "Vídeo",
    "quality": "Qualitat",
    "resolution": "Resolució",
    "bitrate": "Bitrate",
    "volume": "Volum",
    "scene": "Escena",
    "scenes": "Escenes",
    "add scene": "Afegeix una escena",
    "new scene": "Escena nova",
    "delete scene": "Elimina l’escena",
    "remove scene": "Elimina l’escena",
    "rename scene": "Canvia el nom de l’escena",
    "duplicate scene": "Duplica l’escena",
    "guests": "Convidats",
    "guest": "Convidat",
    "waiting": "Esperant",
    "waiting...": "Esperant…",
    "waiting for guests": "Esperant convidats",
    "connected": "Connectat",
    "disconnected": "Desconnectat",
    "connecting": "Connectant",
    "offline": "Fora de línia",
    "online": "En línia",
    "live": "En directe",
    "record": "Grava",
    "recording": "Gravant",
    "start recording": "Inicia la gravació",
    "stop recording": "Atura la gravació",
    "stream": "Retransmet",
    "streaming": "Retransmetent",
    "start stream": "Inicia la retransmissió",
    "stop stream": "Atura la retransmissió",
    "disconnect": "Desconnecta",
    "connect": "Connecta",
    "full screen": "Pantalla completa",
    "fullscreen": "Pantalla completa",
    "solo": "Només",
    "layout": "Disposició",
    "grid": "Graella",
    "speaker": "Qui parla",
    "speaker view": "Vista de qui parla",
    "active speaker": "Qui parla",
    "screen": "Pantalla",
    "screen share": "Comparteix la pantalla",
    "avatar": "Avatar",
    "lock": "Bloqueja",
    "unlock": "Desbloqueja",
    "lock room": "Bloqueja la sala",
    "unlock room": "Desbloqueja la sala",
    "kick": "Expulsa",
    "ban": "Bloqueja",
    "allow": "Permet",
    "deny": "Denega",
    "accept": "Accepta",
    "reject": "Rebutja",
    "join request": "Petició d’entrada",
    "join requests": "Peticions d’entrada",
    "raise hand": "Aixeca la mà",
    "lower hand": "Baixa la mà",
    "reactions": "Reaccions",
    "notes": "Notes",
    "links": "Enllaços",
    "media": "Mèdia",
    "devices": "Dispositius",
    "device": "Dispositiu",
    "background": "Fons",
    "blur": "Desenfoca",
    "flip": "Gira",
    "mirror": "Reflecteix",
    "rotate": "Rota",
    "timer": "Temporitzador",
    "countdown": "Compte enrere",
    "name plate": "Retolació del nom",
    "label": "Etiqueta",
    "position": "Posició",
    "size": "Mida",
    "more": "Més",
    "less": "Menys",
    "back": "Enrere",
    "next": "Següent",
    "done": "Fet",
    "confirm": "Confirma",
    "warning": "Avís",
    "error": "Error",
    "loading...": "Carregant…",
    "reconnecting...": "Reconnectant…",
    "please wait": "Espera un moment",
    "toggle": "Canvia",
    "switch": "Canvia",
    "select": "Selecciona",
    "select camera": "Selecciona la càmera",
    "select microphone": "Selecciona el micròfon",
    "change camera": "Canvia de càmera",
    "change source": "Canvia la font",
    "pause": "Pausa",
    "resume": "Reprèn",
    "refresh": "Actualitza",
    "reload": "Recarrega",
    "search": "Cerca",
    "filter": "Filtra",
    "sorted": "Ordenat",
    "order": "Ordre",
    "up": "Amunt",
    "down": "Avall",
    "top": "A dalt",
    "bottom": "A baix",
    "left": "Esquerra",
    "right": "Dreta",
    "center": "Centre",
    "width": "Amplada",
    "height": "Alçada",
    "seconds": "Segons",
    "minutes": "Minuts",
    "on": "Activat",
    "off": "Desactivat",
    "enabled": "Activat",
    "disabled": "Desactivat",
    "high": "Alta",
    "medium": "Mitjana",
    "low": "Baixa",
    "go": "Ves-hi",
    "load url": "Carrega l’URL",
    "join room": "Entra a la sala",
    "enter a room name to join": "Escriu el nom d’una sala per entrar-hi",
    "enter a room name to quick join": "Escriu el nom d’una sala per entrar-hi ràpidament",
    "enter a website url": "Escriu l’URL d’un lloc web",
    "enter the url to load": "Escriu l’URL per carregar",
    "copy this url into an obs \"browser source\"": "Copia aquesta URL a una «font de navegador» d’OBS",
    "invite others with": "Convida els altres amb",
    "control center for room:": "Centre de control de la sala:",
    "control center for room": "Centre de control de la sala",
    "only the director can hear you currently.": "Ara mateix només el director et pot sentir.",
    "the director has muted you.": "El director t’ha silenciat.",
    "the director has disabled your camera temporarily.": "El director t’ha desactivat la càmera temporalment.",
    "active": "ACTIU",
    "unread chat messages": "Missatges de xat no llegits",
    "links (guest invites & scenes)": "ENLLAÇOS (CONVIDATS I ESCENES)",
    "invite a guest": "CONVIDA UN CONVIDAT",
    "guests can use the link to join the group room": "Els convidats poden fer servir l’enllaç per entrar a la sala de grup",
    "guests hear others": "Els convidats senten els altres",
    "capture a group scene": "CAPTURA UNA ESCENA DE GRUP",
    "use in obs or other studio software to capture the group video mix": "Fes servir OBS o un altre programa d’estudi per capturar la barreja de vídeo del grup",
    "auto-add guests": "Afegeix els convidats automàticament",
    "copy link to clipboard": "Copia l’enllaç al porta-retalls",
    "copy to clipboard": "Copia al porta-retalls",
    "customize": "Personalitza",
    "pending join requests": "Peticions d’entrada pendents",
    "no pending requests": "No hi ha peticions pendents",
    "privacy policy": "Política de privadesa",
    "report abuse": "Denuncia un abús",
    "save transcript": "Desa la transcripció",
    "click here for a quick overview and help": "Clica aquí per veure un resum ràpid i l’ajuda",
    "stop sharing website": "Deixa de compartir el lloc web",
    "toggle the chat": "Mostra o amaga el xat",
    "text chat": "Xat de text",
    "send message": "Envia el missatge",
    "message": "Missatge",
    "enter chat message to send": "Escriu el missatge de xat per enviar",
    "open chat in a new window": "Obre el xat en una finestra nova",
    "playback volume": "Volum de reproducció",
    "toggle the speaker output.": "Activa o silencia la sortida de l’altaveu.",
    "mute speaker output": "Silencia la sortida de l’altaveu",
    "mute the speaker (alt + a)": "Silencia l’altaveu (Alt + A)",
    "mute the mic (ctrl/⌘ + m)": "Silencia el micròfon (Ctrl/⌘ + M)",
    "mute the mic": "Silencia el micròfon",
    "mute microphone": "Silencia el micròfon",
    "mute microphone and shared audio in scene outputs": "Silencia el micròfon i l’àudio compartit a les sortides d’escena",
    "mute in scenes": "Silencia a les escenes",
    "disable the camera (ctrl/⌘ + b)": "Desactiva la càmera (Ctrl/⌘ + B)",
    "disable the camera": "Desactiva la càmera",
    "mute camera": "Silencia la càmera",
    "share a screen with others": "Comparteix una pantalla amb els altres",
    "share a screen": "Comparteix una pantalla",
    "add a screen share": "Afegeix una pantalla compartida",
    "share a website or whep video": "Comparteix un lloc web o un vídeo WHEP",
    "share a website as an embedded iframe": "Comparteix un lloc web com a iframe incrustat",
    "share a website": "Comparteix un lloc web",
    "share screen": "Comparteix la pantalla",
    "full-screen the page": "Posa la pàgina en pantalla completa",
    "picture-in-picture the video mix": "Posa la barreja de vídeo en finestra flotant",
    "picture-in-picture the page": "Posa la pàgina en finestra flotant",
    "picture-in-picture": "Finestra flotant",
    "cycle the cameras": "Passa per les càmeres",
    "cycle cameras": "Passa per les càmeres",
    "enter black-out mode": "Activa el mode de pantalla negra",
    "black out mode": "Pantalla negra",
    "obs remote controller; start/stop and change scenes.": "Control remot d’OBS: inicia, atura i canvia escenes.",
    "remote obs control menu": "Menú de control remot d’OBS",
    "toggle the remote obs controls menu": "Mostra o amaga el menú de control remot d’OBS",
    "room settings": "Configuració de la sala",
    "room settings menu": "Menú de configuració de la sala",
    "toggle the room settings menu": "Mostra o amaga el menú de configuració de la sala",
    "your audio and video settings": "Configuració d’àudio i vídeo",
    "toggle settings menu": "Mostra o amaga el menú de configuració",
    "settings menu": "Menú de configuració",
    "enable director`s microphone or video": "Activa el micròfon o el vídeo del director",
    "you can also enable the director`s video output afterwards by clicking the setting`s button": "També pots activar la sortida de vídeo del director després clicant el botó de configuració",
    "only guests can see this feed": "Només els convidats poden veure aquesta emissió",
    "toggle between the director control-room view and a scene preview-mode.": "Canvia entre la vista de sala de control del director i la vista prèvia d’escena.",
    "open mesh network debug": "Obre la depuració de la xarxa mesh",
    "open mesh network debug visualization to see p2p connections between guests": "Obre la visualització de depuració de la xarxa mesh per veure les connexions P2P entre convidats",
    "save and ask to reload the current page on next site visit": "Desa i demana de recarregar la pàgina en la propera visita",
    "show qr code": "Mostra el codi QR",
    "show as qr code": "Mostra com a codi QR",
    "will remember the room, prompting you the next time you visit if you wish to load this director's room again": "Recordarà la sala i et preguntarà la propera vegada si vols tornar a carregar aquesta sala de director",
    "number of outbound connections": "Nombre de connexions de sortida",
    "number of outbound audio streams": "Nombre de fluxos d’àudio de sortida",
    "number of outbound video streams": "Nombre de fluxos de vídeo de sortida",
    "number of scenes.": "Nombre d’escenes.",
    "total upload bitrate": "Bitrate total de pujada",
    "connection seems good": "La connexió sembla bona",
    "upload file": "Puja un fitxer",
    "hear yourself at 50% volume": "Escolta’t al 50 % de volum",
    "hear yourself": "Escolta’t",
    "select and stream a media file": "Selecciona i retransmet un fitxer multimèdia",
    "stream a media file": "Retransmet un fitxer multimèdia",
    "stream a media file to others": "Retransmet un fitxer multimèdia als altres",
    "hold ctrl (or cmd) to select multiple files": "Mantén Ctrl (o Cmd) per seleccionar diversos fitxers",
    "blind all guests in room (toggle)": "Cega tots els convidats de la sala (canvia)",
    "blind all guests in room": "Cega tots els convidats de la sala",
    "mute all guests in room (toggle)": "Silencia tots els convidats de la sala (canvia)",
    "mute all guests in room": "Silencia tots els convidats de la sala",
    "start/stop google drive recording for all guests": "Inicia o atura la gravació a Google Drive de tots els convidats",
    "start or stop google drive recording for all guests": "Inicia o atura la gravació a Google Drive de tots els convidats",
    "load next guest in queue": "Carrega el següent convidat de la cua",
    "load the next guest in queue": "Carrega el següent convidat de la cua",
    "transfer any file to the group": "Transfereix un fitxer al grup",
    "select file to transfer": "Selecciona el fitxer per transferir",
    "hold ctrl (or cmd) and click to spotlight this video": "Mantén Ctrl (o Cmd) i clica per destacar aquest vídeo",
    "guest 1": "Convidat 1",
    "guest 2": "Convidat 2",
    "guest 3": "Convidat 3",
    "guest 4": "Convidat 4",
    "transfer": "Transfereix",
    "hangup": "Penja",
    "solo talk": "Només conversa",
    "highlight": "Destaca",
    "video off": "Vídeo desactivat",
    "deafen": "Assorda",
    "blind": "Cega",
    "reconnect mic": "Reconnecta el micròfon",
    "add to scene 1": "Afegeix a l’escena 1",
    "add to scene 2": "Afegeix a l’escena 2",
    "add to scene 3": "Afegeix a l’escena 3",
    "add to scene 4": "Afegeix a l’escena 4",
    "scene options": "Opcions de l’escena",
    "scene stats": "Estadístiques de l’escena",
    "no scenes active": "Cap escena activa",
    "bitrate (kbps)": "Bitrate (kb/s)",
    "video codec": "Còdec de vídeo",
    "additional controls": "Controls addicionals",
    "mix order": "Ordre de barreja",
    "create timer": "Crea un temporitzador",
    "record local": "Grava en local",
    "record remote": "Grava en remot",
    "restart whip": "Reinicia WHIP",
    "use meshcast": "Fes servir Meshcast",
    "google drive": "Google Drive",
    "url params": "Paràmetres d’URL",
    "change url": "Canvia l’URL",
    "request file": "Demana un fitxer",
    "group 1": "Grup 1",
    "group 2": "Grup 2",
    "group 3": "Grup 3",
    "group 4": "Grup 4",
    "audio settings": "Configuració d’àudio",
    "video settings": "Configuració de vídeo",
    "video source": "Font de vídeo",
    "high resolution": "Alta resolució",
    "balanced": "Equilibrat",
    "smooth and cool": "Suau i lleuger",
    "audio source(s)": "Font(s) d’àudio",
    "audio output destination": "Destinació de sortida d’àudio",
    "test": "Prova",
    "speaker output is muted in the main control bar.": "La sortida de l’altaveu està silenciada a la barra de control principal.",
    "default avatar / placeholder image": "Avatar o imatge per defecte",
    "no image selected": "Cap imatge seleccionada",
    "select local image": "Selecciona una imatge local",
    "digital video effects": "Efectes de vídeo digitals",
    "blurred background": "Fons desenfocat",
    "background transparent": "Fons transparent",
    "blurred background 2 🧪": "Fons desenfocat 2 🧪",
    "digital greenscreen": "Fons verd digital",
    "virtual background": "Fons virtual",
    "digital zoom": "Zoom digital",
    "overlay image": "Imatge superposada",
    "remove chroma green": "Elimina el verd de croma",
    "horizontal position:": "Posició horitzontal:",
    "preview pip video": "Previsualitza el vídeo en finestra flotant",
    "close settings": "Tanca la configuració",
    "sign out": "Tanca la sessió",
    "hold-to-talk hot-key": "Drecera de prem per parlar",
    "show fullscreen button": "Mostra el botó de pantalla completa",
    "cycle between several audio-visualizations styles": "Passa per diversos estils de visualització d’àudio",
    "configure": "Configura",
    "stop": "Atura",
    "enable": "Activa",
    "clear": "Esborra",
    "open in new tab": "Obre en una pestanya nova",
    "edit url manually": "Edita l’URL manualment",
    "publish via whip": "Publica via WHIP",
    "record as a window": "Grava com a finestra",
    "share from a new tab": "Comparteix des d’una pestanya nova",
    "mirror video": "Reflecteix el vídeo",
    "rotate video": "Gira el vídeo",
    "show control bar": "Mostra la barra de control",
    "hide control bar": "Amaga la barra de control",
    "picture-in-picture all": "Totes en finestra flotant",
    "full-window": "Finestra completa",
    "shrink-window": "Finestra reduïda",
    "pause stream": "Posa la retransmissió en pausa",
    "resume stream": "Reprèn la retransmissió",
    "record to disk": "Grava al disc",
    "snapshot to clipboard": "Copia una captura al porta-retalls",
    "save frame to disk": "Desa un fotograma al disc",
    "toggle draw mode": "Activa o desactiva el mode de dibuix",
    "show stats": "Mostra les estadístiques",
    "audio destination": "Destinació d’àudio",
    "remote controls": "Controls remots",
    "ptz controls": "Controls PTZ",
    "reset autofocus": "Reinicia l’enfocament automàtic",
    "remote hang-up": "Penja en remot",
    "remote reload page": "Recarrega la pàgina en remot",
    "change buffer": "Canvia el búfer",
    "send tip": "Envia un consell",
    "change room settings": "Canvia la configuració de la sala",
    "highlight director (only video guests will see)": "Destaca el director (només el veuran els convidats de vídeo)",
    "mute follows highlight": "Silencia quan es destaca",
    "create global count-down timer": "Crea un compte enrere global",
    "toggle room clock": "Mostra o amaga el rellotge de la sala",
    "allow co-directors to approve held guests": "Permet als codirectors aprovar convidats retinguts",
    "show approval popup for held guests": "Mostra un avís d’aprovació per als convidats retinguts",
    "non-claiming co-director link": "Enllaç de codirector sense reclamació",
    "allow co-directors to change a guest's url": "Permet als codirectors canviar l’URL d’un convidat",
    "embed a sidebar widget for all": "Incrusta un giny lateral per a tothom",
    "local record - start all": "Gravació local - inicia-ho tot",
    "local record - stop all": "Gravació local - atura-ho tot",
    "remote record - start all": "Gravació remota - inicia-ho tot",
    "remote record - stop all": "Gravació remota - atura-ho tot",
    "public (anyone can join)": "Pública (hi pot entrar tothom)",
    "buffer settings": "Configuració del búfer",
    "keyboard shortcuts:": "Dreceres de teclat:",
    "scroll = zoom": "Desplaça = zoom",
    "whip url": "URL de WHIP",
    "⬆️ select window and start publishing": "⬆️ Selecciona una finestra i comença a publicar",
    "🔴 select window and start recording": "🔴 Selecciona una finestra i comença a gravar",
    "close this window": "Tanca aquesta finestra",
    "publish": "Publica",
    "(only guests can see this feed)": "(només els convidats poden veure aquesta emissió)",
    "if disabled, the invited guest will not be able to see or hear anyone in the room.": "Si es desactiva, el convidat no podrà veure ni sentir ningú de la sala.",
    "if disabled, you must manually add a video to a scene for it to appear.": "Si es desactiva, has d’afegir manualment un vídeo a una escena perquè aparegui.",
    "change room video quality:": "Canvia la qualitat de vídeo de la sala:",
    "increase this at your peril. this changes the incoming video quailty that guests in the room sees; mobile devices excluded. set too high and the room may become unstable, leading to lost audio and disconnected guests.": "Augmenta-ho amb compte. Això canvia la qualitat del vídeo que reben els convidats de la sala; els dispositius mòbils no hi compten. Si és massa alt, la sala pot tornar-se inestable i perdre àudio o desconnectar convidats.",
    "allow for remote co-directors": "Permet codirectors remots",
    "set a countdown timer that this guest sees. ctrl (cmd) + click to pause, or hold alt to have show in scenes also.": "Posa un compte enrere que veurà aquest convidat. Ctrl (Cmd) + clic per pausar-lo, o mantén Alt per mostrar-lo també a les escenes.",
    "set a count-up timer that this guest sees. ctrl (cmd) + click to pause.": "Posa un temporitzador de compte endavant que veurà aquest convidat. Ctrl (Cmd) + clic per pausar-lo.",
    "record all the guests": "Grava tots els convidats",
    "hangup the call": "Penja la trucada",
    "hang up": "Penja",
    "alert the host you want to speak": "Avisa l’amfitrió que vols parlar",
    "record your stream to disk": "Grava la teva retransmissió al disc",
    "drop a session marker": "Marca un punt de la sessió",
    "stop screen share recording": "Atura la gravació de la pantalla compartida",
    "stop screen recording": "Atura la gravació de pantalla",
    "cancel the director's video/audio": "Cancel·la el vídeo i l’àudio del director",
    "stop publishing audio and video": "Deixa de publicar àudio i vídeo",
    "disconnect direcotor's cam": "Desconnecta la càmera del director",
    "terms of service": "Condicions del servei",
    "opens in new window": "S’obre en una finestra nova",
    "submit any error logs": "Envia els registres d’error",
    "show help contact info": "Mostra la informació de contacte d’ajuda",
    "how to use this with obs": "Com fer servir això amb OBS",
    "language options": "Opcions d’idioma",
    "add to calendar": "Afegeix al calendari",
    "youtube video demoing how to do this": "Vídeo de YouTube que ho demostra",
    "invite a guest or camera source to publish into the group room": "Convida un convidat o una font de càmera a publicar a la sala de grup",
    "use this link in the obs browser source to capture the video or audio": "Fes servir aquest enllaç a la font de navegador d’OBS per capturar el vídeo o l’àudio",
    "disables echo cancellation and improves audio quality": "Desactiva la cancel·lació d’eco i millora la qualitat d’àudio",
    "audio-only sources are visually hidden from scenes": "Les fonts només d’àudio s’amaguen visualment de les escenes",
    "allow for remote stat monitoring via the monitoring tool": "Permet el monitoratge remot d’estadístiques amb l’eina de monitoratge",
    "the guest will be asked if they want to reload the previous link when revisiting": "Es preguntarà al convidat si vol recarregar l’enllaç anterior quan torni",
    "guest will be prompted to enter a display name": "Es demanarà al convidat un nom visible",
    "display names will be shown in the bottom-left corner of videos": "Els noms visibles es mostraran a la cantonada inferior esquerra dels vídeos",
    "guests not actively speaking will be hidden": "Els convidats que no parlen s’amagaran",
    "show a custom welcome message to the joining guest of this invite link": "Mostra un missatge de benvinguda personalitzat al convidat que entra amb aquest enllaç",
    "show fullscreen button on the guest control bar": "Mostra el botó de pantalla completa a la barra de control del convidat",
    "hide file sharing from guests": "Amaga l’intercanvi de fitxers als convidats",
    "request 1080p60 from the guest instead of 720p60, if possible": "Demana 1080p60 al convidat en lloc de 720p60, si és possible",
    "the default microphone will be pre-selected for the guest": "El micròfon predeterminat quedarà seleccionat per al convidat",
    "the default camera device will selected automatically": "La càmera predeterminada es seleccionarà automàticament",
    "the camera will load in a default safe-mode that may work if other modes fail.": "La càmera es carregarà en un mode segur predeterminat que pot funcionar si fallen altres modes.",
    "the guest won't have access to changing camera settings or screenshare": "El convidat no podrà canviar la configuració de la càmera ni compartir pantalla",
    "allow the guests to pick a virtual backscreen effect": "Permet als convidats triar un efecte de fons virtual",
    "disable animated transitions during video mixing": "Desactiva les transicions animades en barrejar vídeos",
    "hide own screen-share preview": "Amaga la previsualització de la pantalla compartida",
    "bias screen shares toward sharper text": "Prioritza el text nítid a les pantalles compartides",
    "request a higher screen-share bitrate": "Demana un bitrate més alt per compartir pantalla",
    "increase video quality that guests in room see.": "Augmenta la qualitat de vídeo que veuen els convidats de la sala.",
    "the guest will not see their own self-preview after joining": "El convidat no veurà la seva autoprevisualització després d’entrar",
    "guests will have an option to poke the director by pressing a button": "Els convidats tindran un botó per avisar el director",
    "add an audio compressor to the guest's microphone": "Afegeix un compressor d’àudio al micròfon del convidat",
    "add an equalizer to the guest's microphone that the director can control": "Afegeix un equalitzador al micròfon del convidat que el director pot controlar",
    "show some prep suggestions to the guests on connect": "Mostra suggeriments de preparació als convidats en connectar-se",
    "request 30 fps for screen share": "Demana 30 fps per compartir pantalla",
    "show only the screen share feed": "Mostra només la pantalla compartida",
    "the guest's self-video preview will appear tiny in the top right": "La previsualització del convidat apareixerà petita a dalt a la dreta",
    "the guest can only see the director's video, if provided": "El convidat només pot veure el vídeo del director, si n’hi ha",
    "the guest's microphone will be muted on joining. they can unmute themselves.": "El micròfon del convidat començarà silenciat en entrar. El pot activar ell mateix.",
    "have the guest join muted, so only the director can unmute the guest.": "Que el convidat entri silenciat; només el director el pot activar.",
    "the guest will not be asked for a video device on connection": "No es demanarà cap càmera al convidat en connectar-se",
    "guests receive only the director": "Els convidats només reben el director",
    "let the guest choose audio-only joining": "Permet al convidat entrar només amb àudio",
    "guest camera starts muted": "La càmera del convidat comença silenciada",
    "hide own share preview": "Amaga la previsualització de la pròpia compartició",
    "keep the scene output clean for obs": "Mantén la sortida d’escena neta per a OBS",
    "hide the video control bar": "Amaga la barra de control de vídeo",
    "show a muted status icon on remote tiles": "Mostra una icona de silenciat a les peces remotes",
    "the active speakers are made visible automatically": "Qui parla es fa visible automàticament",
    "set the background color to bright green": "Posa el fons de color verd intens",
    "fade videos in over 500ms": "Fa aparèixer els vídeos amb un fundit de 500 ms",
    "videos use an animated transition when being remixed": "Els vídeos fan una transició animada en recombinar-se",
    "use square video corners": "Fes servir cantonades quadrades als vídeos",
    "show a green outline around active speakers": "Mostra un contorn verd al voltant de qui parla",
    "disable audio playback for this scene": "Desactiva la reproducció d’àudio en aquesta escena",
    "disable video playback for this scene": "Desactiva la reproducció de vídeo en aquesta escena",
    "sort scene tiles by display name": "Ordena les peces de l’escena pel nom visible",
    "add a 10px margin around all video elements": "Afegeix un marge de 10 px al voltant de tots els vídeos",
    "exclude the director's audio from this scene": "Exclou l’àudio del director d’aquesta escena",
    "exclude the director's video from this scene": "Exclou el vídeo del director d’aquesta escena",
    "randomize the order videos load into the scene": "Aleatoritza l’ordre en què els vídeos carreguen a l’escena",
    "playback the video with mono-channel audio": "Reprodueix el vídeo amb àudio mono",
    "hide tally indicators": "Amaga els indicadors de tall",
    "have the videos fit their respective areas, even if it means cropping a bit": "Ajusta els vídeos a la seva àrea, encara que es retalli una mica",
    "have videos be aligned with sizing designed for vertical video": "Alinea els vídeos amb mides pensades per a vídeo vertical",
    "add a small playback buffer to smooth jitter": "Afegeix un petit búfer de reproducció per suavitzar la fluctuació",
    "optimize the scene for 4:3 video": "Optimitza l’escena per a vídeo 4:3",
    "optimize the scene for square video": "Optimitza l’escena per a vídeo quadrat",
    "remotely change the volume of this guest; updates on release. dbl-click to reset.": "Canvia el volum d’aquest convidat en remot; s’actualitza en deixar anar. Doble clic per reiniciar.",
    "mute this guest everywhere": "Silencia aquest convidat a tot arreu",
    "disable video preview": "Desactiva la previsualització de vídeo",
    "low-quality preview": "Previsualització de baixa qualitat",
    "high-quality preview": "Previsualització d’alta qualitat",
    "send a direct message to this user.": "Envia un missatge directe a aquest usuari.",
    "enter your message here": "Escriu el missatge aquí",
    "toggle between the message appearing as a large overlay and as normal chat": "Canvia entre mostrar el missatge com a superposició gran i com a xat normal",
    "move the user to another room, controlled by another director": "Mou l’usuari a una altra sala, controlada per un altre director",
    "force the user to disconnect. they can always reconnect.": "Força la desconnexió de l’usuari. Sempre es pot tornar a connectar.",
    "toggle solo voice chat or hold ctrl/cmd when selecting to make it two-way private.": "Activa el xat de veu en solitari o mantén Ctrl/Cmd en seleccionar per fer-lo privat en els dos sentits.",
    "solo this video everywhere. (hold ctrl/cmd to just make video larger)": "Mostra només aquest vídeo a tot arreu. (Mantén Ctrl/Cmd per fer-lo més gran)",
    "disable this guest's video track": "Desactiva la pista de vídeo d’aquest convidat",
    "toggle the remote guest's speaker output": "Activa o silencia la sortida d’altaveu del convidat remot",
    "hide this guest everywhere": "Amaga aquest convidat a tot arreu",
    "toggle the remote guest's display output": "Activa o silencia la sortida de pantalla del convidat remot",
    "add this video to any remote '&scene=1'": "Afegeix aquest vídeo a qualsevol «&scene=1» remot",
    "add this video to any remote '&scene=2'": "Afegeix aquest vídeo a qualsevol «&scene=2» remot",
    "remotely mute this audio in all remote '&scene' views": "Silencia aquest àudio en remot a totes les vistes «&scene» remotes",
    "add to scene 5": "Afegeix a l’escena 5",
    "add to scene 6": "Afegeix a l’escena 6",
    "add to scene 7": "Afegeix a l’escena 7",
    "add to scene 8": "Afegeix a l’escena 8",
    "activate or reload this video device": "Activa o recarrega aquest dispositiu de vídeo",
    "remote audio settings": "Configuració d’àudio remota",
    "advanced video settings": "Configuració avançada de vídeo",
    "pro-audio mode": "Mode d’àudio professional",
    "hide audio-only sources": "Amaga les fonts només d’àudio",
    "remote monitoring": "Monitoratge remot",
    "invite saved to cookie": "Convidació desada a la cookie",
    "ask for display name": "Demana el nom visible",
    "show display names": "Mostra els noms visibles",
    "show active speakers": "Mostra qui parla",
    "show welcome message": "Mostra el missatge de benvinguda",
    "hide file sharing": "Amaga l’intercanvi de fitxers",
    "this can cause video playback to lag": "Això pot fer que el vídeo vagi amb retard",
    "1080p60 video if available": "Vídeo 1080p60 si està disponible",
    "auto-select default microphone": "Selecciona automàticament el micròfon predeterminat",
    "auto-select default camera": "Selecciona automàticament la càmera predeterminada",
    "compatibility mode": "Mode de compatibilitat",
    "hide settings button": "Amaga el botó de configuració",
    "uses more cpu and freezes the video if the guest doesn't keep the tab visible.": "Fa servir més CPU i congela el vídeo si el convidat no manté la pestanya visible.",
    "virtual backgrounds": "Fons virtuals",
    "disable animations": "Desactiva les animacions",
    "pretty experimental and limited browser support, though relatively low cpu usage.": "És bastant experimental i té poc suport dels navegadors, però fa servir poca CPU.",
    "p2p chunked-mode": "Mode fragmentat P2P",
    "hide local share": "Amaga la compartició local",
    "sharper screen share": "Pantalla compartida més nítida",
    "screen share bitrate": "Bitrate de la pantalla compartida",
    "only use with powerful computers and small groups!!": "Fes-ho servir només amb ordinadors potents i grups petits!!",
    "guests see hd video": "Els convidats veuen vídeo en HD",
    "disable self-preview": "Desactiva l’autoprevisualització",
    "display 'raise-hand' button": "Mostra el botó d’aixecar la mà",
    "enable audio compressor": "Activa el compressor d’àudio",
    "enable equalizer as option": "Activa l’equalitzador com a opció",
    "show guest setup tips": "Mostra consells de configuració als convidats",
    "prefix screenshare ids": "Posa un prefix als identificadors de pantalla compartida",
    "can select an avatar image": "Pot triar una imatge d’avatar",
    "30 fps screen share": "Pantalla compartida a 30 fps",
    "screen share only": "Només pantalla compartida",
    "uses a server to restream data, rather than p2p.": "Fa servir un servidor per retrocedir les dades, en lloc de P2P.",
    "stream via server": "Retransmet via servidor",
    "mini self-preview": "Mini autoprevisualització",
    "show rule-of-thirds grid": "Mostra la graella de terços",
    "only see the director's video": "Només veu el vídeo del director",
    "muted; guest can unmute": "Silenciat; el convidat pot activar el so",
    "muted; director can unmute": "Silenciat; el director pot activar el so",
    "guest joins with no camera": "El convidat entra sense càmera",
    "obfuscate with invite.cam": "Ofusca amb Invite.cam",
    "director-only guests": "Convidats només per al director",
    "mic-only option": "Opció només de micròfon",
    "camera muted on join": "Càmera silenciada en entrar",
    "8-channel output": "Sortida de 8 canals",
    "this can cause audio clicking issues": "Això pot fer clics a l’àudio",
    "can reduce packet loss video corruption in obs on pc": "Pot reduir la pèrdua de paquets i la corrupció de vídeo a OBS en PC",
    "use h264 codec": "Fes servir el còdec H.264",
    "clean obs output": "Sortida neta per a OBS",
    "hide video controls": "Amaga els controls de vídeo",
    "show muted status": "Mostra l’estat de silenciat",
    "green background": "Fons verd",
    "fade-in videos": "Vídeos amb fundit d’entrada",
    "animate mixing": "Anima la barreja",
    "square corners": "Cantonades quadrades",
    "show speaker outline": "Mostra el contorn de qui parla",
    "video only": "Només vídeo",
    "audio only": "Només àudio",
    "sort by name": "Ordena pel nom",
    "add margin to videos": "Afegeix marge als vídeos",
    "unlock the video bitrate (20-mbps)": "Desbloqueja el bitrate de vídeo (20 Mb/s)",
    "this can cause higher cpu load for everyone in the room": "Això pot fer augmentar la CPU de tothom a la sala",
    "exclude director audio": "Exclou l’àudio del director",
    "exclude director video": "Exclou el vídeo del director",
    "randomize tile order": "Aleatoritza l’ordre de les peces",
    "force mono audio": "Força l’àudio mono",
    "include director": "Inclou el director",
    "hide tally": "Amaga els indicadors de tall",
    "crop video to fit": "Retalla el vídeo perquè hi càpiga",
    "vertical video mode": "Mode de vídeo vertical",
    "add jitter buffer": "Afegeix un búfer contra la fluctuació",
    "4:3 scene mode": "Mode d’escena 4:3",
    "square scene mode": "Mode d’escena quadrada",
    "learn more about url parameters at": "Aprèn més sobre els paràmetres d’URL a",
    "apply settings": "Aplica la configuració",
    "audio-only sources can be stylized in different ways": "Les fonts només d’àudio es poden estilitzar de diverses maneres",
    "cannot hear others": "No poden sentir els altres",
    "cannot see videos": "No poden veure vídeos",
    "clear image": "Esborra la imatge",
    "close this window to stop publishing.": "Tanca aquesta finestra per deixar de publicar.",
    "constant audio bitrate or variable audio bitrate": "Bitrate d’àudio constant o variable",
    "current index order of this video": "Posició actual d’aquest vídeo",
    "digital zoom controls": "Controls de zoom digital",
    "draw on the screen": "Dibuixa a la pantalla",
    "effect amount control": "Control de la intensitat de l’efecte",
    "enable custom password": "Activa una contrasenya personalitzada",
    "enter a url for the sidebar page": "Escriu l’URL de la pàgina lateral",
    "enter the remote obs password here": "Escriu aquí la contrasenya d’OBS remot",
    "enter the room name here": "Escriu aquí el nom de la sala",
    "enter the room password here": "Escriu aquí la contrasenya de la sala",
    "face detection api not detected": "No s’ha detectat l’API de detecció de cares",
    "face tracker": "Seguiment de la cara",
    "face mesh (slow load) 👨‍🔬": "Malla facial (càrrega lenta) 👨‍🔬",
    "anonymous mask 👨‍🔬": "Màscara anònima 👨‍🔬",
    "auto face crop 👨‍🔬": "Retall automàtic de la cara 👨‍🔬",
    "dog ears and nose 👨‍🔬": "Orelles i nas de gos 👨‍🔬",
    "experimental": "Experimental",
    "for advanced url options and parameters,": "Per a opcions i paràmetres avançats d’URL,",
    "further notes:": "Més notes:",
    "go back a slide": "Torna una diapositiva enrere",
    "back a slide": "Diapositiva enrere",
    "next slide": "Diapositiva següent",
    "hide this window": "Amaga aquesta finestra",
    "listen to this guest via your left audio speaker (audio channel 1)": "Escolta aquest convidat per l’altaveu esquerre (canal d’àudio 1)",
    "listen to this guest via your right audio speaker (audio channel 2)": "Escolta aquest convidat per l’altaveu dret (canal d’àudio 2)",
    "load a website url": "Carrega l’URL d’un lloc web",
    "mirror the video of this guest globally": "Reflecteix el vídeo d’aquest convidat a tot arreu",
    "rotate the video of this guest globally": "Gira el vídeo d’aquest convidat a tot arreu",
    "not visible": "No visible",
    "optional": "Opcional",
    "pop-out clock toggle": "Mostra o amaga el rellotge emergent",
    "reload the page": "Recarrega la pàgina",
    "remote guest plays out midi events. toggles. hold ctrl(cmd) to replay instead of toggle.": "El convidat remot reprodueix esdeveniments MIDI. Canvia. Mantén Ctrl (Cmd) per reproduir en lloc de canviar.",
    "remote guest plays out midi events on ch 1only.": "El convidat remot reprodueix esdeveniments MIDI només al canal 1.",
    "remove background noise, but may limit audio quality": "Elimina el soroll de fons, però pot limitar la qualitat d’àudio",
    "request the statistics of this video in any active scene": "Demana les estadístiques d’aquest vídeo en qualsevol escena activa",
    "restart whip publishing connection (e.g., to meshcast/mediamtx)": "Reinicia la connexió de publicació WHIP (p. ex. a Meshcast/MediaMTX)",
    "screen share mode 1": "Mode de pantalla compartida 1",
    "screen share mode 2": "Mode de pantalla compartida 2",
    "screen share mode 3": "Mode de pantalla compartida 3",
    "see director only": "Només veu el director",
    "select a location that is closest to both you and your audience.": "Tria la ubicació més propera a tu i a la teva audiència.",
    "send custom audio mix to this guest - select which audio sources they hear": "Envia una barreja d’àudio personalitzada a aquest convidat: tria quines fonts sent",
    "set a countdown timer that this guest sees. ctrl (cmd) + click to pause.": "Posa un compte enrere que veurà aquest convidat. Ctrl (Cmd) + clic per pausar-lo.",
    "sets your max total allowed upload bandwidth; across all connections": "Fixat el màxim d’amplada de banda de pujada permesa, entre totes les connexions",
    "shift this video down in order": "Baixa aquest vídeo en l’ordre",
    "shift this video up in order": "Puja aquest vídeo en l’ordre",
    "show mini preview": "Mostra la mini previsualització",
    "show a picture-in-picture button on the control bar": "Mostra un botó de finestra flotant a la barra de control",
    "show a fullscreen button on the control bar": "Mostra un botó de pantalla completa a la barra de control",
    "toggle midi c1": "Activa o desactiva MIDI C1",
    "toggle midi d1": "Activa o desactiva MIDI D1",
    "toggle midi e1": "Activa o desactiva MIDI E1",
    "toggle midi f1": "Activa o desactiva MIDI F1",
    "toggle midi g1": "Activa o desactiva MIDI G1",
    "toggle midi a0": "Activa o desactiva MIDI A0",
    "transfer to a new room": "Transfereix a una sala nova",
    "using this may cause audio-issues on some systems": "Fer servir això pot causar problemes d’àudio en alguns sistemes",
    "when enabled, highlight will unmute the highlighted guest and mute the other guests. manual unmute changes can still be made afterwards.": "Quan està activat, Destaca activa el so del convidat destacat i silencia els altres. Després es pot canviar el silenci manualment.",
    "which audio bitrate target would you prefer?": "Quin bitrate d’àudio prefereixes?",
    "which video bitrate target would you prefer?": "Quin bitrate de vídeo prefereixes?",
    "which video codec would you prefer to be used if available?": "Quin còdec de vídeo prefereixes si està disponible?",
    "press a key here": "Prem una tecla aquí",
    "tip: hold ctrl (command) to select multiple": "Consell: mantén Ctrl (Cmd) per seleccionar-ne diversos",
    "disable video sharing between guests": "Desactiva la compartició de vídeo entre convidats",
    "🎙️default audio bitrate": "🎙️Bitrate d’àudio per defecte",
    "🎙️32-kbps": "🎙️32 kb/s",
    "🎙️64-kbps": "🎙️64 kb/s",
    "🎙️128-kbps": "🎙️128 kb/s",
    "🎙️256-kbps": "🎙️256 kb/s",
    "🎙️vbr": "🎙️VBR",
    "🎙️denoise off": "🎙️Sense reducció de soroll",
    "🎙️auto gain off": "🎙️Sense guany automàtic",
    "🎙️mono": "🎙️Mono",
    "🎦default video bitrate": "🎦Bitrate de vídeo per defecte",
    "🎦500-kbps": "🎦500 kb/s",
    "🎦2500-kbps": "🎦2500 kb/s",
    "🎦6000-kbps": "🎦6000 kb/s",
    "🎦20000-kbps": "🎦20000 kb/s",
    "🎦vp9": "🎦VP9",
    "🎦h264": "🎦H.264",
    "🎦vp8": "🎦VP8",
    "🎦av1": "🎦AV1",
    "this is the preview of the director's audio and video output.": "Aquesta és la previsualització de la sortida d’àudio i vídeo del director.",
    "add to outlook calendar": "Afegeix al calendari d’Outlook",
    "add to yahoo calendar": "Afegeix al calendari de Yahoo",
    "&stereo=2 can be added to guests to turn off audio effects, such as echo cancellation and noise-reduction.": "Es pot afegir &stereo=2 als convidats per desactivar efectes d’àudio, com la cancel·lació d’eco i la reducció de soroll.",
    "-kbps": "kb/s",
    "2160p60 video capture": "Captura de vídeo 2160p60",
    "activate or reload this video device.": "Activa o recarrega aquest dispositiu de vídeo.",
    "add more here!": "Afegeix-ne més aquí!",
    "adding &showonly=some_obs_virtualcam to the guest invite links allows for only a single video to be seen by the guests; this can be output of the obs virtual camera for example": "Afegir &showonly=SOME_OBS_VIRTUALCAM als enllaços d’invitació permet que els convidats només vegin un vídeo; per exemple, la sortida de la càmera virtual d’OBS.",
    "adds &noclaim so the co-director link will not try to claim the room": "Afegeix &noclaim perquè l’enllaç de codirector no intenti reclamar la sala",
    "allow the guest to select a file to upload to the director. once shared, it will show in the chat as a download link.": "Permet al convidat triar un fitxer per pujar-lo al director. Quan es comparteixi, apareixerà al xat com un enllaç de descàrrega.",
    "allow the guest to select an avatar image for when they hide their camera": "Permet al convidat triar una imatge d’avatar quan amagui la càmera",
    "attempt so fix microphone issues by reconnecting it.'": "Intenta arreglar problemes del micròfon reconnectant-lo.'",
    "attempts to capture the same resolution that the window/display is displayed at": "Intenta capturar la mateixa resolució a què es mostra la finestra o pantalla",
    "ctrl (cmd) + alt + d to toggle": "Ctrl (Cmd) + Alt + D per activar o desactivar",
    "change user parameters": "Canvia els paràmetres de l’usuari",
    "channel 4 carries bass (lfe) in obs 7.1. use another channel for voice.": "El canal 4 porta els greus (LFE) a OBS 7.1. Fes servir un altre canal per a la veu.",
    "choose a hotkey for hold-to-talk. if using electron capture, elevate privilleges to have it become global": "Tria una drecera per a Prémer per parlar. Amb Electron Capture, eleva privilegis perquè funcioni a tot el sistema",
    "choose this window in the browser picker. publishing starts when you share.": "Tria aquesta finestra al selector del navegador. La publicació comença quan comparteixes.",
    "clear site's local browser storage and saved settings": "Esborra l’emmagatzematge local i la configuració desada del lloc",
    "clear site's local storage and settings": "Esborra l’emmagatzematge local i la configuració del lloc",
    "click": "Clic",
    "disable fit-to-window optmized video scaling for added sharpness; increases cpu / network load though.": "Desactiva l’escalat optimitzat a la finestra per guanyar nitidesa; això augmenta la càrrega de CPU i de xarxa.",
    "enable 8-channel audio output into obs studio, if 7.1-channel audio support is also enabled in obs": "Activa la sortida d’àudio de 8 canals cap a OBS Studio, si OBS també té activat el suport d’àudio 7.1",
    "enter username or email pattern (e.g., @johndoe, email:*@company.com)": "Escriu un patró d’usuari o correu (p. ex. @johndoe, email:*@company.com)",
    "force the remote sender to issue a keyframe to all scenes, fixing pixel smearing issues.": "Força l’emissor remot a enviar un fotograma clau a totes les escenes, per arreglar el fresseig de píxels.",
    "guest muted scenes": "Escenes silenciades del convidat",
    "have screen-shares stream id's use a predictable prefixed value instead of a random one.": "Que els identificadors de pantalles compartides facin servir un prefix previsible en lloc d’un valor aleatori.",
    "if you transfer a guest from one room to another, they won't know which room they have been transferred to.": "Si passes un convidat d’una sala a una altra, no sabrà a quina sala l’has passat.",
    "increase sharpness": "Augmenta la nitidesa",
    "join by room name here": "Entra pel nom de la sala aquí",
    "let the browser control the mic's gain automatically": "Deixa que el navegador controli el guany del micròfon automàticament",
    "local to this browser and selected remote stream. normal webrtc buffering is browser-limited; chunked mode uses a separate buffer.": "Local per a aquest navegador i el flux remot seleccionat. El búfer WebRTC normal està limitat pel navegador; el mode fragmentat fa servir un búfer separat.",
    "make the invite url encoded, so parameters are harder to tinker with by guests. this also debrands the interface and gives it a new domain name.": "Codifica l’URL d’invitació perquè els convidats tinguin més difícil tocar els paràmetres. També treu la marca de la interfície i li dona un domini nou.",
    "obs will see a guest's video in high-quality; the default video bitrate is 2500kbps. setting higher bitrates will improve motion.": "OBS veurà el vídeo del convidat en alta qualitat; el bitrate de vídeo per defecte és de 2500 kb/s. Un bitrate més alt millora el moviment.",
    "only the director's video will be visible to guests and within group scenes. (hold ctrl/cmd to just make video larger)": "Només el vídeo del director serà visible per als convidats i a les escenes de grup. (Mantén Ctrl/Cmd per fer només el vídeo més gran)",
    "raise hand button": "Botó d’aixecar la mà",
    "remotely reload the guest's page with a new url": "Recarrega la pàgina del convidat en remot amb una URL nova",
    "see the": "Veure el",
    "show an approval popup to directors/co-directors when a guest is held": "Mostra un avís d’aprovació als directors o codirectors quan un convidat està retingut",
    "show an ovelaid grid on the guest's preview video to help with self-centering of the guest.": "Mostra una graella superposada a la previsualització del convidat per ajudar-lo a centrar-se.",
    "show labels": "Mostra les etiquetes",
    "sign out of sso": "Tanca la sessió de SSO",
    "start recording this remote stream to this local drive. *experimental*'": "Comença a gravar aquest flux remot al disc local. *Experimental*'",
    "stereo audio or mono; must have denoise off for this to work.": "Àudio estèreo o mono; cal tenir la reducció de soroll desactivada perquè funcioni.",
    "switch this guest's camera and microphone between direct connections and meshcast": "Canvia la càmera i el micròfon d’aquest convidat entre connexions directes i Meshcast",
    "the remote guest will record their local stream and upload it to your google drive. *experimental*": "El convidat remot gravarà el seu flux local i el pujarà al teu Google Drive. *Experimental*",
    "the remote guest will record their local stream to their local drive. *experimental*": "El convidat remot gravarà el seu flux local al seu disc. *Experimental*",
    "the language you want to hear when live translation is available": "L’idioma que vols sentir quan hi hagi traducció en directe",
    "the solo view link of the director's video.": "L’enllaç de vista en solitari del vídeo del director.",
    "the state of the scenes, such as which videos are active in a scene, are lost when the director resets the control-room or the scene.": "L’estat de les escenes, com quins vídeos són actius, es perd quan el director reinicia la sala de control o l’escena.",
    "this can cause guests to be too quiet or have feedback/echo issues": "Això pot fer que els convidats sonin massa baix o que tinguin retroalimentació o eco",
    "this guest will only hear audio from your left or right mic channel. make everyone has &stereo=1 added to their url to enable two-channel audio.": "Aquest convidat només sentirà l’àudio del canal esquerre o dret del teu micròfon. Cal que tothom tingui &stereo=1 a l’URL per activar l’àudio de dos canals.",
    "this guest will only hear audio your channel 1 mic source. make everyone has &stereo=1 added to their url to enable two-channel audio.": "Aquest convidat només sentirà l’àudio de la font de micròfon del canal 1. Cal que tothom tingui &stereo=1 a l’URL per activar l’àudio de dos canals.",
    "this guest will only hear audio your channel 2 mic source. make everyone has &stereo=1 added to their url to enable two-channel audio.": "Aquest convidat només sentirà l’àudio de la font de micròfon del canal 2. Cal que tothom tingui &stereo=1 a l’URL per activar l’àudio de dos canals.",
    "this mode encodes the video and audio into chunks, which are shared with multiple viewers. limited browser support. can potentially reduce cpu and improve video quality, but will rely on a buffer.": "Aquest mode codifica el vídeo i l’àudio en fragments que es comparteixen amb diversos espectadors. Té poc suport dels navegadors. Pot reduir la CPU i millorar la qualitat de vídeo, però depèn d’un búfer.",
    "this scene will allow a director's video/audio to appear as if it were a guest.": "Aquesta escena permetrà que el vídeo i l’àudio del director apareguin com si fos un convidat.",
    "use meshcast servers to restream video data from this guest to its viewers, reducing the cpu and upload load in some cases. will increase latency a bit.": "Fes servir servidors Meshcast per retransmetre les dades de vídeo d’aquest convidat als espectadors; en alguns casos redueix la càrrega de CPU i de pujada. Augmenta una mica la latència.",
    "user": "Usuari",
    "vp8 is typically the default video codec, but using &codec=vp9 or &codec=h264 as a url in obs can help to reduce corrupted video puke issues.": "VP8 sol ser el còdec de vídeo per defecte, però fer servir &codec=vp9 o &codec=h264 a l’URL d’OBS pot ajudar a reduir la corrupció de vídeo.",
    "videos will appear of low quality on purpose for guests and director; this is to save bandwidth and cpu resources. it will be high-quality within obs still though.": "Els vídeos es veuran de baixa qualitat a propòsit per als convidats i el director; serveix per estalviar amplada de banda i CPU. A OBS encara es veuran en alta qualitat.",
    "welcome. this is the director's control-room for the group-chat.": "Benvingut. Aquesta és la sala de control del director per al xat de grup.",
    "you can host a group chat with friends using a room. share the blue link to invite guests who will join the chat automatically.": "Pots fer un xat de grup amb amics amb una sala. Comparteix l’enllaç blau per convidar els convidats que entraran al xat automàticament.",
    "you can use the auto-mixing group scenes, the green links, to auto arrange multiple videos for you in obs.": "Pots fer servir les escenes de grup amb barreja automàtica, els enllaços verds, per ordenar diversos vídeos automàticament a OBS.",
    "you can use this control room to record isolated video or audio streams, but it is an experimental feature still.": "Pots fer servir aquesta sala de control per gravar vídeos o àudios aïllats, però encara és una funció experimental.",
    "⚠️ increase this at your peril. this changes the incoming video quailty that guests in the room sees; mobile devices excluded. set too high and the room may become unstable, leading to lost audio and disconnected guests.": "⚠️ Augmenta-ho sota la teva responsabilitat. Això canvia la qualitat del vídeo que reben els convidats de la sala; els dispositius mòbils no hi compten. Si és massa alt, la sala pot tornar-se inestable i perdre àudio o desconnectar convidats.",
    "https://invite.cam is a free service provided that can help obfuscuate the url parameters of an invite link given to guests.": "https://invite.cam és un servei gratuït que ajuda a amagar els paràmetres d’URL d’un enllaç d’invitació donat als convidats.",
    "region": "Regió",
    "tip:": "Consell:",
  };
  // Only anchored patterns for labels with numbers; no word-by-word
  // replacement, so English phrases never become half-translated hybrids.
  const CA_PHRASES = [
    [/^guest (\d+)$/i, "Convidat $1"],
    [/^add to scene (\d+)$/i, "Afegeix a l’escena $1"],
    [/^remove from scene (\d+)$/i, "Elimina de l’escena $1"],
    [/^group (\d+)$/i, "Grup $1"],
    [/^scene (\d+)$/i, "Escena $1"],
    [/^add\/remove from group (\d+)$/i, "Afegeix o treu del grup $1"],
    [/^isolate to audio channel (\d+)$/i, "Aïlla al canal d’àudio $1"],
    [/^send midi (.+) on channel 1$/i, "Envia MIDI $1 al canal 1"],
    [/^slot (\d+)$/i, "Espai $1"],
  ];
  const SKIP_TAGS = new Set(["SCRIPT", "STYLE", "NOSCRIPT", "TEXTAREA", "CODE", "PRE", "SVG"]);
  function translateText(raw) {
    const lead = raw.match(/^\s*/)?.[0] || "";
    const tail = raw.match(/\s*$/)?.[0] || "";
    const core = raw.slice(lead.length, raw.length - tail.length);
    if (!core || !/[A-Za-z]/.test(core)) return raw;
    if (core.includes("://") || /^https?:/i.test(core)) return raw;
    const lower = core.toLowerCase();
    if (CA[lower]) return lead + CA[lower] + tail;
    let next = core;
    for (const [pattern, replacement] of CA_PHRASES) next = next.replace(pattern, replacement);
    return lead + next + tail;
  }
  function skipNode(node) {
    for (let el = node.nodeType === 1 ? node : node.parentElement; el; el = el.parentElement) {
      if (SKIP_TAGS.has(el.tagName) || el.id === BAR_ID || el.isContentEditable) return true;
    }
    return false;
  }
  function translateTree(root) {
    if (!root || skipNode(root)) return;
    if (root.nodeType === 3) {
      const next = translateText(root.nodeValue || "");
      if (next !== root.nodeValue) root.nodeValue = next;
      return;
    }
    if (root.nodeType !== 1 && root.nodeType !== 9 && root.nodeType !== 11) return;
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      if (skipNode(node)) continue;
      const next = translateText(node.nodeValue || "");
      if (next !== node.nodeValue) node.nodeValue = next;
    }
    const elements = root.querySelectorAll ? root.querySelectorAll("[title], [placeholder], [aria-label]") : [];
    for (const el of elements) {
      if (skipNode(el)) continue;
      for (const attr of ["title", "placeholder", "aria-label"]) {
        const value = el.getAttribute(attr);
        if (!value) continue;
        const next = translateText(value);
        if (next !== value) el.setAttribute(attr, next);
      }
    }
  }
  function startTranslation() {
    document.documentElement.lang = "ca";
    if (window.__litscastTranslating) return;
    window.__litscastTranslating = true;
    let queued = false;
    const flush = () => {
      queued = false;
      translateTree(document.body || document.documentElement);
    };
    const schedule = () => {
      if (queued) return;
      queued = true;
      setTimeout(flush, 80);
    };
    const observer = new MutationObserver((records) => {
      let relevant = false;
      for (const record of records) {
        if (record.type === "attributes") {
          if (record.target.id === BAR_ID) continue;
          relevant = true;
          break;
        }
        for (const node of record.addedNodes) {
          if (node.nodeType === 1 && node.id === BAR_ID) continue;
          relevant = true;
          break;
        }
        if (relevant) break;
        if (record.type === "characterData" && record.target.parentElement?.id !== BAR_ID) {
          relevant = true;
          break;
        }
      }
      if (relevant) schedule();
    });
    observer.observe(document.documentElement, {
      childList: true,
      subtree: true,
      characterData: true,
      attributes: true,
      attributeFilter: ["title", "placeholder", "aria-label"],
    });
    flush();
  }
  const BAR_ID = "litscast-bar";
  const STYLE_ID = "litscast-mask-style";

  function addStyle() {
    if (document.getElementById(STYLE_ID)) return;
    const style = document.createElement("style");
    style.id = STYLE_ID;
    style.textContent = STYLE;
    (document.head || document.documentElement).appendChild(style);
  }

  function addBar() {
    const header = document.getElementById("header");
    if (!header) return false;
    if (document.getElementById(BAR_ID)) return true;
    const room = new URLSearchParams(location.search).get("director") || "";
    const bar = document.createElement("div");
    bar.id = BAR_ID;
    const mark = document.createElement("span");
    mark.className = "lc-mark";
    mark.textContent = "L";
    const brand = document.createElement("span");
    brand.className = "lc-brand";
    brand.textContent = "Litscast";
    const sep = document.createElement("span");
    sep.className = "lc-sep";
    const title = document.createElement("span");
    title.className = "lc-title";
    title.textContent = "Sala de control";
    const spacer = document.createElement("span");
    spacer.className = "lc-spacer";
    const roomLabel = document.createElement("span");
    roomLabel.className = "lc-room";
    roomLabel.appendChild(document.createTextNode("Sala "));
    const code = document.createElement("code");
    code.textContent = room || "—";
    roomLabel.appendChild(code);
    const guestUrl = () => {
      const block = document.querySelector("#director_block_1");
      const link = (block?.textContent || block?.value || "").trim();
      if (/^https?:\/\//.test(link)) return link;
      const params = new URLSearchParams(location.search);
      const dir = params.get("director") || room;
      const pw = params.get("password") || "";
      return `https://vdo.ninja/?room=${encodeURIComponent(dir)}&password=${encodeURIComponent(pw)}`;
    };
    const copyText = async (text) => {
      try {
        if (navigator.clipboard?.writeText) {
          await navigator.clipboard.writeText(text);
          return true;
        }
      } catch (_) {}
      const area = document.createElement("textarea");
      area.value = text;
      area.style.position = "fixed";
      area.style.opacity = "0";
      document.body.appendChild(area);
      area.select();
      let ok = false;
      try { ok = document.execCommand("copy"); } catch (_) {}
      area.remove();
      return ok;
    };
    const copyInvite = document.createElement("button");
    copyInvite.className = "lc-btn";
    copyInvite.type = "button";
    copyInvite.textContent = "Copia l’enllaç";
    copyInvite.title = "Copia l’enllaç per convidar un convidat";
    copyInvite.addEventListener("click", async () => {
      const ok = await copyText(guestUrl());
      const old = copyInvite.textContent;
      copyInvite.textContent = ok ? "Copiat!" : "No s’ha pogut copiar";
      setTimeout(() => { copyInvite.textContent = old; }, 1600);
    });
    const qr = document.createElement("button");
    qr.className = "lc-btn";
    qr.type = "button";
    qr.textContent = "QR";
    qr.title = "Mostra el codi QR per convidar un convidat";
    qr.addEventListener("click", () => showQr(guestUrl(), copyText));
    const reload = document.createElement("button");
    reload.className = "lc-btn";
    reload.type = "button";
    reload.textContent = "Recarrega";
    reload.title = "Recarrega la sala de control";
    reload.addEventListener("click", () => location.reload());
    bar.append(mark, brand, sep, title, spacer, roomLabel, copyInvite, qr, reload);
    header.appendChild(bar);
    document.documentElement.classList.add("litscast-masked");
    const wanted = room ? `Litscast · Sala de control · ${room}` : "Litscast · Sala de control";
    const setTitle = () => {
      if (document.title !== wanted) document.title = wanted;
    };
    setTitle();
    if (!window.__litscastMaskTitle) {
      window.__litscastMaskTitle = setInterval(setTitle, 500);
    }
    return true;
  }

  function showQr(url, copyText) {
    let modal = document.getElementById("litscast-qr");
    if (!modal) {
      modal = document.createElement("div");
      modal.id = "litscast-qr";
      const card = document.createElement("div");
      card.className = "lc-qr-card";
      const title = document.createElement("div");
      title.className = "lc-qr-title";
      title.textContent = "Convidat · escaneja el codi QR";
      const img = document.createElement("img");
      img.alt = "Codi QR per entrar a la sala";
      const text = document.createElement("div");
      text.className = "lc-qr-url";
      const actions = document.createElement("div");
      actions.className = "lc-qr-actions";
      const copy = document.createElement("button");
      copy.type = "button";
      copy.textContent = "Copia l’enllaç";
      const close = document.createElement("button");
      close.type = "button";
      close.textContent = "Tanca";
      close.addEventListener("click", () => modal.classList.remove("open"));
      actions.append(copy, close);
      card.append(title, img, text, actions);
      modal.appendChild(card);
      modal.addEventListener("click", (event) => {
        if (event.target === modal) modal.classList.remove("open");
      });
      document.body.appendChild(modal);
    }
    const img = modal.querySelector("img");
    const text = modal.querySelector(".lc-qr-url");
    const copy = modal.querySelector(".lc-qr-actions button");
    text.textContent = url;
    img.src = `https://api.qrserver.com/v1/create-qr-code/?size=240x240&data=${encodeURIComponent(url)}`;
    copy.onclick = async () => {
      const ok = await copyText(url);
      copy.textContent = ok ? "Copiat!" : "No s’ha pogut copiar";
      setTimeout(() => { copy.textContent = "Copia l’enllaç"; }, 1600);
    };
    modal.classList.add("open");
  }

  function install() {
    addStyle();
    startTranslation();
    if (addBar()) return;
    document.documentElement.classList.add("litscast-masked");
    const setTitle = () => {
      if (document.title !== "Litscast · Sala de control") {
        document.title = "Litscast · Sala de control";
      }
    };
    setTitle();
    if (!window.__litscastMaskTitle) {
      window.__litscastMaskTitle = setInterval(setTitle, 500);
    }
    const observer = new MutationObserver(() => {
      if (addBar()) observer.disconnect();
    });
    observer.observe(document.documentElement || document, { childList: true, subtree: true });
    setTimeout(() => observer.disconnect(), 15000);
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", install);
  } else {
    install();
  }
})();
