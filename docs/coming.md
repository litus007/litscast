# Properament

Aquestes coses s'estan construint o planificant i encara no són en cap versió.
Cada una serà a l'API, a la CLI i a MCP, així com a l'aplicació.

## Següent

- **Windows:** un instal·lador signat i una càmera virtual Media Foundation.
  Avui ja hi ha una previsualització x64 sense signar a la pàgina de versions;
  omet les DLL de la càmera virtual fins que l'instal·lador estigui signat.
- **Més ràpid.** Més rondes de [proves de rendiment davant d'OBS](benchmarks.md)
  i les correccions que indiquen.
- **Més control remot.** Vídeo i so en directe per als monitors remots (avui
  l'aplicació d'escriptori mostra els motors remots com a imatges fixes a fins
  a 5 fps, sense so), i triar on es reprodueix el seu so.
- **Continuacions** per als llenços (una mescla d'àudio separada per llenç,
  importar els llenços d'OBS 31), les màscares i la qualitat automàtica.

## Idees

- **Executar connectors reals d'OBS:** filtres i fonts d'OBS en un procés
  auxiliar al costat del motor.
- El protocol propi d'Elgato Stream Deck, perquè funcionin les seves accions
  oficials (avui Stream Deck funciona amb connectors de la comunitat sobre
  obs-websocket).
- [Escenes com a codi](scenes-as-code.md): fotogrames clau, shaders, TSX i
  dades en directe; filtres de shader WGSL empaquetats en [connectors](plugins.md)
  i fonts WebAssembly (els filtres `kind = "shader"` independents ja surten).
- Més endavant: retransmissió SRT i WHIP, NDI, Syphon, connectors Audio Unit.

A la 0.0.17: fotogrames més estables, una aplicació més lleugera i la primera
lectura del xat de Twitch. A la 0.0.16: zoom al ratolí, màscares editades
sobre la imatge i una aplicació més lleugera. A la 0.0.15: amagar aplicacions
d'una pantalla, i gravacions que continuen quan el fitxer d'una font s'atura.
A la 0.0.14: Cerca, Configuració cercable i la guia de disseny d'escenes. A la
0.0.13: Tapa, pautes, avisos de so en directe i espectacles anteriors amb
capítols. A la 0.0.12: eines per a agents d'IA, historial de configuració amb
desfer, la plantilla d'inici de retransmissió, el xat de Twitch i l'àudio del
VOD. A la 0.0.11: el nou escriptori, la previsualització de Windows i
Diagnòstics. A la 0.0.8: un llenç per a cada destí, màscares avançades i
qualitat automàtica. Abans: projectors i multivisió, la importació d'OBS, el
búfer de repetició, la càmera virtual i obs-websocket. Vegeu el
[README](../README.md#funcions).