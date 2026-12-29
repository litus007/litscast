# Pautes

Una pauta és una acció que el motor executa tot sol, una vegada: quan acaba
un compte enrere a la pantalla, després d'una estona o a una hora concreta.
Planifica l'espectacle, defineix les pautes i desconnecta; el motor continua
tenint l'hora.

Passa l'espectacle de «Properament» a «En directe» quan el seu compte enrere
arriba a 0:00, excepte si ja has sortit en directe a mà:

```sh
litscast cue set --when-countdown-ends countdown --switch live --dry-run   # llegeix el pla
litscast cue set --when-countdown-ends countdown --switch live
```

```text
1 cue waiting, in this order:
1. When the countdown in "Starting soon" ends, at 20:05:00 (in 4:12), switch to "Live", unless the show has moved on by then.
```

A l'aplicació, les propietats d'un compte enrere tenen **Quan acabi, canvia a**,
i Eines › Afegeix una pauta… defineix les altres més habituals. Les pautes en
espera es llisten sota el programa, amb Hold i una opció de cancel·lar cada una.

`countdown` és l'id d'una font de text amb `countdown_seconds`; la
[plantilla d'inici de retransmissió](streaming.md) en crea una amb
`--countdown 5`.

```sh
litscast cue set break --at 21:00 --switch be-right-back
litscast cue set mic --after 5m --do audio.unmute --args '{"source":"mic"}'
litscast cue list                 # què espera, i què ha passat amb les últimes
litscast cue hold                 # no es dispara res fins a `litscast cue release`
litscast cue cancel break         # o --all
```

## Per a agents

Els mètodes, i les eines MCP, són `cue_set`, `cue_list`, `cue_cancel` i
`cue_hold`. Tots quatre retornen el mateix: les pautes en espera en ordre,
`text` (tot el pla en paraules, per llegir-ho a la persona), `notes`, i
`recent` (les últimes 64 que s'han disparat, fallat, omès o cancel·lat).

```json
{"method": "cue_set", "params": {"dry_run": true, "by": "my-agent", "cues": [
  {"id": "go-live", "when": {"countdown_ends": "countdown"},
   "do": {"action": "scene.switch", "args": {"scene": "live"}}},
  {"id": "wrap", "when": {"at": "22:00"}, "only_if_scene": "live",
   "do": {"action": "scene.switch", "args": {"scene": "ending"}}}
]}}
```

- `dry_run` no defineix res i retorna el pla amb les pautes ja en espera.
  Deixa'l fora per definir-les: totes, o cap si una té un problema.
- `when` és un de `countdown_ends` (un id de font), `after_seconds` (d'1 a
  86400), `at` (RFC 3339, o `20:00` segons el rellotge de l'ordinador del motor),
  `stream_live`, `recording_started`, `scene_on_air` (`{"scene": "live"}`) o
  `bitrate_below` (`{"kbps": 1000}`). `bitrate_below` dispara quan una
  retransmissió en directe envia menys de N kb/s de vídeo i àudio durant un
  segon, passats 5 segons des de l'inici.
- `do` és una [acció de drecera](hotkeys.md) amb els seus arguments.
- Un id que ja està en espera es rebutja tret que donis `replace: true`,
  així els agents no se sobreescriuen entre ells.
- `status.cues` i `overview.cues` mostren quantes n'esperen, si estan en
  pausa i les tres properes en paraules. Torna a llegir `cue_list` després de
  `cues_changed`, `cue_fired`, `cue_skipped` i `setup_changed`.

## Quan una pauta no es dispara

S'omet, mai no es dispara tard, i `cue_skipped` en diu el motiu.

| Què ha passat | Què fa la pauta |
|---|---|
| Has canviat de l'escena del compte enrere mentre retransmeties, gravaves o alimentaves la càmera virtual | S'omet a l'hora que hauria acabat, tret que torni a estar en antena llavors |
| Has mirat altres escenes sense res a la sortida | Espera la propera execució del compte enrere |
| El compte enrere s'ha aturat i tornat a posar en antena | Segueix la nova execució |
| El compte enrere és a dues escenes i canvies entre elles | Continua, i la pauta també |
| S'ha editat la durada del compte enrere | Segueix el nou final; s'omet si ja ha passat |
| El compte enrere, l'escena o la font s'ha eliminat o el seu id ha canviat | `apply` i `overview` nomenen la pauta afectada a `problems`. Desfés abans del moment per evitar que s'ometi |
| S'està fent servir una altra col·lecció d'escenes | El mateix, encara que tingui els mateixos ids. Tornar enrere ho arregla |
| L'escena ja és en antena | S'omet |
| Les pautes estaven en pausa en el seu moment | S'omet llavors. Reprendre-les no dispara res que s'hagi perdut |
| Més de 5 segons tard, després de dormir per exemple | S'omet, amb un avís |
| S'ha canviat el rellotge de l'ordinador | `at` segueix el rellotge; `after_seconds` i els comptes enrere no |

## Límits

- `only_if_scene` i els comptes enrere segueixen el que veuen els espectadors al
  llenç de l'acció. Sota la Tapa, això és l'escena de tapa. El negre no
  coincideix amb cap escena.
- `scene.switch` tria el programa fins i tot en mode estudi. Sota la Tapa tria
  el que torna quan destapes, sense tocar la previsualització.
- Una pauta no pot commutar res (algú potser ho ha fet a mà abans) ni canviar
  el perfil o la col·lecció d'escenes. Pot aturar una retransmissió. Per
  iniciar-la amb `streaming.start`, la pauta ha de dur `confirm: true`: algú
  confirma que el directe pot començar sense ella.
- Fins a 64 pautes poden esperar alhora, fins a 24 hores endavant. Un compte
  enrere que no ha acabat un dia després de definir la seva pauta no la
  dispara mai.
- Fins a quatre accions en segon pla, com desar captures de pantalla, poden
  executar-se alhora. Els canvis d'escena, les edicions de la configuració i
  les marques s'executen en ordre. La Tapa té el seu propi treballador perquè
  pugui disparar-se fins i tot durant un desament lent. Quan els treballadors
  estan ocupats, un avís i `cue_list` nomenen les pautes que encara esperen.
  Les pots cancel·lar. S'aplica el mateix límit de cinc segons.
- Les pautes són separades de la configuració. Desfés les deixa igual.
  Aturar el motor les esborra. Després d'un error, `litscast cue list` mostra
  les pautes en espera com a omeses. Torna-les a definir si l'espectacle
  encara les necessita. `litscast restart` i les actualitzacions de l'aplicació
  esperen mentre qualsevol pauta estigui en marxa.
- El compte enrere funciona mentre el programa funciona: mentre retransmets,
  graves o tens la previsualització oberta.