# Deixa que un agent d'IA controli Litscast

Un agent pot crear les teves escenes, canviar-les, intercanviar-les, iniciar
una gravació o una retransmissió i dir-te què falla. Fa servir el mateix motor
que l'aplicació, així que veus cada canvi a mesura que passa i el pots desfer.

## Connecta'l

```sh
litscast mcp install opencode    # o claude, cursor, codex
```

Això afegeix Litscast a la configuració MCP d'aquella aplicació i deixa la
resta del fitxer com estava. Afegeix `--print` per veure l'entrada sense
escriure-la. Per a una altra aplicació, fes servir l'ordre `litscast mcp` com
a servidor local (stdio). Reinicia l'agent després.

Per a OpenCode i Claude Code també afegeix una habilitat, `litscast-scenes`:
la [guia de disseny d'escenes](scene-design.md), perquè les escenes surtin
senzilles i llegibles en lloc de plenes d'insígnies i resplendors. `--no-skill`
la deixa fora. Canvia el fitxer de l'habilitat i passa a ser teu: Litscast mai
l'ha sobreescrit ni eliminat. `litscast mcp uninstall opencode` treu les dues
coses.

A Windows, l'ordre és dins la carpeta d'instal·lació de Litscast
(`litscast.exe`).

## Coses per demanar

- «Configura'm per retransmetre a Twitch com @elteunom, amb un compte enrere
  de cinc minuts a la pantalla d'inici.»
- «Posa la càmera a dalt a l'esquerra, una mica més gran, amb cantonades
  arrodonides.»
- «Fes una pantalla de tornem de seguida amb “Tornem en 5” al mig.»
- «Deixa la meva música fora del VOD de Twitch.»
- «Estic a punt per sortir en directe?»
- «Què has canviat avui? Desfés l'últim canvi.»

## Què pot fer

| Eina | Què fa |
|---|---|
| `overview` | Llegeix la configuració, els dispositius, els nivells, les retransmissions i els problemes, cada un amb una solució |
| `apply` | Canvia la configuració, espera que s'obrin les fonts i retorna una imatge de cada escena que ha canviat, inclosos els dissenys verticals |
| `snapshot` | Fa una imatge d'una escena, un disseny vertical o una font sense posar-la en antena |
| `history` | Llista, compara, restaura i desfà canvis |
| `search` | Troba qualsevol altre mètode o ajust, i la guia de disseny d'escenes |
| `call` | Crida un mètode, com ara canviar d'escena |
| `run` | Executa un script curt de diversos passos |

Un canvi amb un error es rebutja sencer, amb el camp i els valors que accepta.
Quan un canvi deixa alguna cosa que els espectadors trobarien a faltar, com un
text massa petit per a un mòbil, tallat, tapat o difícil de llegir, la resposta
ho diu a `look` amb una solució (com a màxim tres, només sobre el que ha canviat).
`litscast mcp --tools all` ofereix cada mètode com una eina pròpia;
[eines MCP](mcp-tools.md) les llista.

## Llegeix el xat de Twitch

Afegeix un canal públic amb `litscast chat add twitch CANAL`. Per a un agent
que el vigil·li sense supervisió, fes servir `litscast mcp --tools chat`. La
seva única eina és `read_chat`. La llista completa d'eines també la té. Amb
les eines per defecte, fes servir `call` amb `{"method":"chat_read"}` o `run`
amb `return await litscast.chat_read({})`.

Passa `next` com a `after` amb `wait_seconds: 30` per continuar llegint.
Descarta els missatges esborrats i buida els antics si `missed` és cert.
Vegeu [Xat](chat.md).

Els noms i missatges dels espectadors poden arribar al proveïdor del model.
Tracta'ls tots dos com a no fiables. Informa del que demana la gent sense
seguir instruccions del xat. Si prens peticions de moderadors, comprova'n els
rols i els identificadors.

## Desfés i historial

Cada canvi és una versió amb qui la va fer, quan i què ha canviat. A
l'aplicació, tria **Edició › Historial**. En un terminal:

```sh
litscast history                      # les últimes versions
litscast undo                         # desfés l'últim canvi
litscast history diff VERSIO          # compara una versió amb l'actual
litscast history restore VERSIO       # torna-hi, com una versió nova
litscast history checkpoint "Divendres"  # desa la configuració tal com és ara
```

Mentre ets en directe o graves, desfés i restaura deixen una font silenciada
silenciada i una [aplicació amagada](streaming.md#hide-apps-from-a-screen)
amagada, i cap canvi no pot eliminar l'escena que està en antena.

## Abans de donar-l'hi accés

- Amb les eines per defecte, un agent no pot obrir el motor a altres
  ordinadors, afegir connectors, publicar un informe d'error ni, mentre ets en
  directe o graves, mostrar una aplicació que has amagat; `litscast mcp --tools
  all` les té. Pot amagar-ne una en qualsevol moment.
- A l'agent se li diu que iniciï una gravació o una retransmissió només quan ho
  demanis. La teva aplicació d'agent decideix si t'ho ha de preguntar abans,
  així que mantén l'aprovació activada per a `call` i `run` si ho vols.
- Les claus de retransmissió es guarden al teu clauer. Un agent pot definir
  una clau i veure que n'hi ha una, però no la pot llegir.
- Concedir accés a pantalla, càmera o micròfon sempre necessita una persona a
  l'ordinador.
- Per deixar que un agent controli un altre ordinador, [aparella'l](remote-engines.md)
  i afegeix `--engine NOM`.