# Litscast: millores de rendiment i visuals

Document de treball. Recull les propostes de rendiment i visuals i el que ja
està fet.

## Estat

Fet en aquesta passada:

- **Rendiment:** assignador `mimalloc` a `litscast-rune` i `litscastd` a
  Windows, per reduir la fragmentació en sessions llargues.
- **Rendiment:** el compositor de previsualitzacions (Windows) ja no reserva un
  vector a cada fotograma; reutilitza la llista de marques entre fotogrames
  (`crates/litscast-rune/src/compositor/gpu.rs`).
- **Rendiment:** script de compilació amb optimització guiada per perfil
  (`scripts/pgo-build.sh`).
- **Visual:** nanses de selecció del llenç més grans (12×12 amb contorn fosc) i
  més contrast en el contorn de selecció, l'antic i el cursor d'ajust (àrea de
  captura de 8 px).
- **Finestra:** la icona de Litscast surt a la barra de títol i a la barra de
  tasques (`crates/litscast-rune/src/window_icon.rs`, `WM_SETICON`).
- **Diagnòstic de consum per element:** cada font mesura el temps de CPU de
  preparació (importació, filtres i grup) i la seva part de GPU segons els
  píxels dibuixats; cada destí mesura el temps de codificació de vídeo i el
  reparteix entre les sortides que comparteixen el codificador (CPU si és
  programari, GPU si és maquinari). Quan una font o un destí passa del 10 %,
  la interfície ho mostra a la fila del mesclador i al detall del destí.
- **Diagnòstic de consum:** el governador desa un historial de les últimes 8
  decisions (motiu, consum detectat i límits resultants) i el mostra a
  Configuració › Avançat › Qualitat automàtica amb el consum detectat en
  català (CPU, GPU, codificador, xarxa, disc, memòria o temperatura).
- **Multichannel:** ja era possible (diversos destins per llenç); afegida guia
  pas a pas a `docs/getting-started.md`.
- **Compilació:** substituïda una funció inestable de Rust a
  `crates/litscast-protocol/src/obs.rs` per una expressió estable.
- **Català:** interfície traduïda (finestra principal, menús, Configuració,
  assistent inicial, escenes, fonts, mesclador, propietats, projectors,
  historial, biblioteca, dreceres i diagnòstics). Documents traduïts:
  `README.md`, `docs/getting-started.md`, `docs/agents.md`, `docs/cues.md`,
  `docs/coming.md`, `docs/android.md`, `website/public/index.html`,
  `website/public/llms.txt`.
- **Logo:** marca nova (L + ones de retransmissió) en SVG, PNG i ICO.

Pendent: la resta de punts de la llista de dalt, que necessiten canvis més
profunds al motor i al compositor, i la resta de documents de `docs/`.

## Rendiment

1. **Textures D3D11 compartides amb zero-copy** a Windows. Impacte esperat:
   menys CPU i menys latència, sobretot en 4K60.

2. **Una sola conversió de color per font.**
   - Convertir a NV12 un cop per font i reutilitzar la mateixa textura per a
     la gravació, el programa i la previsualització.
   - Fer servir shaders de conversió (o el camí de vídeo de wgpu) en lloc de
     bucles a la CPU.

3. **Codificadors de maquinari compartits.**
   - Una sessió de codificador per sortida i còdec, no una per fitxer, per
     estalviar memòria de vídeo i inicialitzacions.
   - Permetre codificació asíncrona amb una cua de pocs fotogrames per sortida.

4. **Escriptura a disc agrupada.** Agrupar escriptures dels fitxers ISO en
   blocs grans (per exemple 1 MiB) i fer `fdatasync` alineat amb el punt de
   control de cada mig segon. Redueix la pressió de CPU quan hi ha molts
   fitxers ISO alhora.

5. **Àudio sense assignacions en el camí en temps real.**
   - Camins sense bloquejos ni `malloc` al callback d'àudio.
   - Mesclador amb SIMD i comptadors de nivell actualitzats a 30 Hz en lloc de
     cada bloc.
   - Un sol rellotge d'àudio per dispositiu compartit entre fonts.

6. **Interfície més lleugera.**
   - Limitació de repintat a la freqüència del monitor; no repintar els panells
     que no canvien.
   - Miniatura de multivisió actualitzada a 10–15 fps configurables, no a cada
     fotograma del programa.
   - Cau de text (atles de glifs) i cau d'icones persistents entre arrencades.
   - Arrencada en paral·lel de l'enumeració de dispositius i càrrega mandrosa
     de pàgines de Configuració.

7. **Compilació guiada per perfil.**
   - PGO o BOLT per a `litscast-rune` i `litscastd` en la compilació de
     distribució.
   - Memòria cau dels mòduls WebAssembly compilats per als filtres.

8. **Governador més intel·ligent.**
   - Histèresi explícita per evitar oscil·lacions d'amunt i avall.
   - Baixar primer el multivisió i les miniatures abans que el bitrate.

## Visuals

1. **Sistema de disseny unificat.** Fitxer de testimonis (colors, espaiat,
   radis, tipografia, ombres) que la interfície Rune consumeixi, en comptes de
   valors escampats.

2. **Jerarquia i densitat.**
   - Tres densitats (compacta, normal, còmoda) per a pantalles petites.
   - Monitor de programa més gran per defecte; panells laterals plegables amb
     recordatori de mida.

3. **Moviment i resposta.**
   - Transicions de 120–180 ms amb corba de sortida suau per a menús, diàlegs i
     canvis de panell.
   - Respectar «Redueix el moviment» del sistema.
   - Retorn visual immediat en prémer botons de transport.

4. **Tipografia i números.**
   - Mona Sans per a la interfície i Martian Mono per a valors (temps, fps,
     bitrate) amb xifres tabulars perquè el temporitzador no bellugui.
   - Contrast mínim AA en textos secundaris sobre fons foscos.

5. **Guia visual** de dues passes per al mode estudi la primera vegada.

6. **Llenç d'escena.**
   - Guies d'alineació i regles opcionals, indicador d'àrea segura per a
     plataformes (Twitch, TikTok), i ajust automàtic a la finestra.
   - Vores de selecció amb nanses més grans i una etiqueta d'angle.

7. **Senyal i accessibilitat.**
   - Estats en directe i previsualització amb doble codi (color i forma o
     text), per ser visibles amb daltonisme.
   - Indicador de gravació parpellejant respectant les preferències del
     sistema.
   - Dreceres de teclat visibles als consells de cada botó.
   - Navegació completa per teclat i anells d'enfocament clars.

## Diagnòstic de consum per font i destí

El governador ja identifica si el problema és de CPU, GPU, codificador,
pujada, disc, memòria o temperatura, i ja actua sol (baixa previsualitzacions,
bitrate del destí i vídeo ISO), dient el motiu al missatge «Qualitat
automàtica» de la barra d'estat. Fet en aquesta passada:

- Historial de les últimes 8 decisions del governador amb el motiu, el consum
  detectat i els límits resultants; es mostra a Configuració › Avançat ›
  Qualitat automàtica.
- El consum detectat es tradueix al català (CPU, GPU, codificador de vídeo,
  pujada de xarxa, disc, temperatura, memòria).
- Els detalls de cada destí ja mostren el bitrate, la congestió i els
  fotogrames perduts de cada destí per separat.

El que falta és saber **quin element** consumeix:

- Mesurar el cost de CPU i GPU de cada font (pantalla, càmera, navegador) i
  de cada destí (codificació i xarxa), i mostrar-ho al costat de cada element
  de la interfície quan el consum sigui alt.
- Proposar una correcció concreta: pausar una previsualització, baixar la
  resolució d'un llenç o tancar una font que no s'usa.
- Fer que el governador comprovi primer el destí o la font que més consumeix
  abans de baixar tot el bitrate.

## Ordre suggerit

1. Acabar la traducció de la resta de `docs/*.md` i de les pantalles que
   falten.
2. Còpia zero de fotogrames i una conversió de color per font.
3. Sistema de disseny i densitats.
4. Estats buits, moviment i accessibilitat.
5. PGO/BOLT i assignador.
