# Litscast

**Una alternativa gratuïta i de codi obert a OBS per a Windows que grava cada font en un fitxer propi i que els agents d'IA poden controlar.**

Litscast és una aplicació de gravació de pantalla i retransmissió escrita en
Rust. Funciona com OBS, amb escenes, fonts, transicions i un mesclador d'àudio,
i a més desa cada pantalla, finestra i càmera en un fitxer separat a plena
qualitat (gravació ISO), tot amb el mateix rellotge. Respon a les eines
d'obs-websocket que ja fas servir i els agents d'IA el poden controlar per MCP.
Llicència MIT o Apache 2.0.

Ara mateix Litscast és per a Windows x64. També hi ha una
[aplicació per a Android](docs/android.md) per retransmetre des del mòbil, amb
la pantalla o la càmera (inclosa la frontal per gravar-se en mode selfie).

![Litscast gravant: l'escena Pantalla mostra la sortida del terminal amb una foto d'imatge dins d'imatge i un títol, a sobre del temporitzador de gravació, els fotogrames per segon, els fotogrames perduts i la CPU; a sota hi ha les escenes, les fonts amb les insígnies ISO, el mesclador d'àudio, les transicions i el panell de Controls](docs/images/app.png)

[Baixada](#baixada) ·
[Començament](docs/getting-started.md) ·
[Litscast comparat amb OBS](#litscast-comparat-amb-obs) · [Preguntes freqüents](#preguntes-freqüents)

## Per què canviar d'OBS

- **Cada font en el seu fitxer.** Corregeix un pla a l'editor sense tornar a
  gravar: el vídeo del programa més un fitxer per a cada pantalla, finestra i
  càmera, alineats per un fitxer de sessió.
- **Porta la teva configuració d'OBS.** Al primer arrencament, Litscast troba
  les teves col·leccions d'escenes i perfils d'OBS i els importa; tot el que no
  es pot traslladar apareix llistat amb el motiu. Les eines que parlen
  obs-websocket funcionen sense canvis.
- **El teu agent d'IA el pot controlar.** Connecta OpenCode, Claude Code, Codex
  o Cursor amb una ordre. Cada canvi és una versió que pots desfer
  ([connecta un agent](docs/agents.md)).
- **Es pot automatitzar.** L'aplicació, l'ordre `litscast` i els agents
  controlen el mateix motor.

## Litscast comparat amb OBS

| | Litscast | OBS Studio |
|---|---|---|
| Preu i llicència | Gratuït, MIT o Apache 2.0 | Gratuït, GPL |
| Plataformes | Windows x64 i Android |
| Escenes, fonts, transicions, Mode estudi | Sí | Sí |
| Cada font com un fitxer propi (ISO), amb un sol rellotge | Integrat | No integrat (connector de tercers Source Record) |
| Editar els fitxers ISO després de gravar | Exporta una presa a Final Cut Pro, Premiere Pro o Resolve | No, cal un altre editor |
| Control | Aplicació, CLI `litscast`, MCP i obs-websocket v5 (desactivat per defecte) | Aplicació, obs-websocket i scripts |
| Agents d'IA | Integrats (MCP) | Eines de tercers sobre obs-websocket |
| Historial de configuració: comparar, restaurar i desfer qualsevol canvi | Integrat | Desfer fins a tancar |
| Música fora del VOD de Twitch | Un interruptor a cada font | Sí, per pista d'àudio |
| Búfer de repetició | Sí | Sí |
| Càmera virtual | Aviat (cal un instal·lador signat) | Sí, madura |
| Diversos destins de retransmissió alhora | Integrat (RTMP/RTMPS) | Connector de tercers |
| Projectors i multivisió | Sí | Sí |
| Llenços addicionals (9:16, quadrat…), cada un amb les seves escenes i destins | Integrat | Connectors de tercers |
| Màscares de forma, degradat i vídeo | Integrades | Connector de tercers |
| Ajusta la qualitat en directe quan l'ordinador va just | Integrat (mai la gravació) | No |
| Experiència | Nova, en alfa | Anys d'experiència |

## Funcions

- Escenes i fonts: pantalles, finestres, càmeres, micròfons, àudio d'escriptori,
  àudio d'una aplicació, imatges, vídeos, text, comptes enrere, xat de Twitch i
  pàgines web, amb filtres i un mesclador d'àudio.
- Transicions, incloses les de punxada amb màscares de pista, i Mode estudi.
- Gravació ISO: qualsevol font com un fitxer propi, més el programa, amb un
  `.session.json` que diu on comença cada fitxer i on cau cada canvi d'escena i
  cada marca. Cada fitxer ISO pot portar el seu propi so.
- Preses segures davant d'errors: els fitxers es confirmen cada mig segon i es
  reparen al proper arrencament. Pausa i reprèn en el mateix fitxer, i marques.
- **Exporta una presa** per a Final Cut Pro, Premiere Pro o DaVinci Resolve:
  `litscast project export-nle` escriu un projecte amb cada angle a la seva
  pista, sense tornar a codificar.
- **Control remot:** aparella't amb un altre ordinador de la teva xarxa
  (Configuració › Motors remots) i controla'n el motor.
- **Projectors i multivisió:** el programa, la previsualització, qualsevol
  escena o font a pantalla completa o en una finestra, i una multivisió amb
  senyal (vermell programa, verd previsualització).
- **Un llenç per a cada destí:** fins a vuit llenços a més del principal.
- **Màscares avançades:** de forma, de degradat i de font.
- **Búfer de repetició:** guarda els darrers 5–300 segons del programa.
- Retransmissió a Twitch, YouTube, Kick, Facebook, TikTok (amb l'adreça i la
  clau de TikTok LIVE Studio) o qualsevol servidor RTMP/RTMPS, o a diversos
  alhora.
- **Qualitat automàtica:** mentre graves o retransmetes, un governador baixa
  les retransmissions, les previsualitzacions i els llenços addicionals quan
  l'ordinador va just, mai el programa ni els fitxers ISO.
- **Tapa:** un botó amaga tot als espectadors i silencia els micròfons.
- **Cerca:** Ctrl+K troba qualsevol escena, font, transició, menú o ajust.
- **Historial:** cada canvi és una versió amb qui la va fer i quan. Desfés-la,
  compara o restaura.
- **Pautes i espectacles anteriors:** escenes que canvien soles a una hora o
  quan acaba un compte enrere, i un registre de cada espectacle amb capítols.
- **Fora del VOD de Twitch:** posa música en directe i deixa-la fora de la
  gravació que desa Twitch.
- Compatibilitat amb obs-websocket v5 (`litscast websocket enable`), CLI
  `litscast` i eines MCP per a agents.
- Actualitzacions automàtiques.

**Properament:** vegeu [Properament](docs/coming.md). La resta de punts de
rendiment i visuals són a [Millores proposades](docs/millores-litscast.md).

## Baixada

### Windows

1. Obtén `Litscast-…-windows-x64-setup.exe` de
   [Versions](https://github.com/anomalyco/litscast/releases).
2. Executa'l. L'instal·lador encara no està signat, així que SmartScreen mostra
   un avís: tria **Més informació** i després **Executa igualment**.

Necessites Windows 11 o 10 de 64 bits. Litscast és en alfa: espera-te asprors
i tingues un gravador de còpia de seguretat per al que no puguis repetir.

### Android

L'aplicació d'Android es compila des de la carpeta `android/` del repositori.
El projecte està acabat de compilar com a APK de prova a
`android/app/build/outputs/apk/debug/app-debug.apk`; les passes per compilar-la
i instal·lar-la són a [docs/android.md](docs/android.md).

## Primers passos

1. **Obre Litscast i permet l'accés.** La primera vegada que graves, Windows
   demana accés a la càmera, al micròfon i a la captura de pantalla.
2. **Tria un inici.** *Comença amb aquest PC* crea escenes ja fetes amb la teva
   pantalla, càmera i micròfon. *Importa des d'OBS* porta una col·lecció
   d'escenes d'OBS.
3. **Grava.** Prem **Inicia la gravació** i després **Atura**. **Fitxer ›
   Mostra els enregistraments** obre la carpeta.

Més a [Començament](docs/getting-started.md).

## Preguntes freqüents

**Puc importar les meves escenes d'OBS?**
Sí. *Importa des d'OBS* (o `litscast setup import-obs`) llegeix col·leccions
d'escenes i perfils d'OBS i llista tot el que no té equivalent a Litscast. La
[taula de paritat amb OBS](docs/obs-parity.md) mostra com s'assigna cada font,
filtre i transició.

**Funciona amb el meu Stream Deck?**
A través d'obs-websocket. Executa `litscast websocket enable`; imprimeix
l'adreça (`ws://127.0.0.1:4455`) i una contrasenya un cop. Introdueix-les a la
configuració d'OBS WebSocket de l'eina.

**Puc editar dins Litscast?**
No, Litscast és un gravador. Exporta una presa al teu editor:
`litscast project export-nle` escriu un projecte de Final Cut Pro, Premiere Pro,
Resolve o OpenTimelineIO amb cada font ISO a la seva pista.

**Un agent d'IA pot configurar o controlar la meva retransmissió?**
Sí. [Connecta'l](docs/agents.md) i demana el que vulguis. Tot el que canvia a
la teva configuració és a **Edició › Historial**, amb Desfés.

**Pot retransmetre a Twitch o YouTube?**
Sí: Twitch, YouTube, Kick, Facebook, TikTok (servei Personalitzat amb
l'adreça de TikTok LIVE Studio) o qualsevol servidor RTMP/RTMPS, o diversos
alhora. Vegeu [Retransmissió](docs/streaming.md).

**On van les meves gravacions?**
A `~/Videos/Litscast` (la carpeta de vídeos de l'usuari), excepte si tries una
altra carpeta a Configuració › Gravació, una carpeta per gravació. Cada presa
conté el vídeo del programa, un fitxer per font ISO (`SCREEN-…`, `CAMERA-…`) i
un `.session.json`. Els fitxers es confirmen cada mig segon i es reparen al
proper arrencament. [Més sobre preses segures](docs/crash-safe-takes.md).

**És gratuït? És de codi obert?**
Sí i sí: gratuït, MIT o Apache 2.0. És una aplicació nova escrita en Rust, no
un fork d'OBS, i no es va llegir ni copiar cap codi d'OBS.

## Documentació

- [Començament](docs/getting-started.md),
  [gravació](docs/recording.md), [retransmissió](docs/streaming.md)
- [Dreceres de teclat](docs/hotkeys.md), [pautes](docs/cues.md),
  [escenes com a codi](docs/scenes.md), [connectors](docs/plugins.md)
- [Deixa que un agent d'IA controli Litscast](docs/agents.md) i la seva
  [guia de disseny d'escenes](docs/scene-design.md)
- Referències: [CLI](docs/cli.md), [fitxers de configuració](docs/setup-reference.md),
  [eines MCP per a agents](docs/mcp-tools.md)
- [Proves de rendiment davant d'OBS](docs/benchmarks.md),
  [paritat amb OBS](docs/obs-parity.md), [properament](docs/coming.md),
  [Android](docs/android.md), [millores proposades](docs/millores-litscast.md),
  [rendiment a Windows](docs/windows-performance.md)

---

Compilar des del codi, com funciona per dins i com contribuir-hi:
[CONTRIBUTING.md](.github/CONTRIBUTING.md). Amb llicència
[MIT](LICENSE-MIT) o [Apache 2.0](LICENSE-APACHE); les llicències de tercers
són a [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES).
