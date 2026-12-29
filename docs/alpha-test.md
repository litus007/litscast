# Prova alfa: llista del dia a dia

Pla A.7. És el full de ruta: unes dues hores i mitja, gairebé totes amb la
gravació corrent sola.

## 1. Instal·lar (5 minuts)

Instal·la Litscast amb l'instal·lador de Windows (`Litscast-…-windows-x64-setup.exe`)
o compila'l des del codi:

```sh
cargo build --release
```

Obre l'aplicació i comprova que el motor respon:

```sh
litscast doctor   # permisos, codificadors, dispositius i disc
```

Arregla el que `doctor` marqui. `tune` ha de dir que la teva configuració hi
cap.

## 2. Abans de gravar (5 minuts)

Prepara la teva configuració real: càmera, micròfon, captura de pantalla o
finestra. Grava el programa i els fitxers ISO, i retransmet alhora a un destí
on puguis anar en directe.

## 3. La sessió llarga (2 hores)

Mentre grava, fes el que fas en una sessió normal, repartit en les dues hores:

- canvia d'escena i posa'n una en directe des del mode estudi;
- pausa i reprèn (panell de Controls o la teva drecera);
- afegeix una marca i divideix un cop (`litscast split`);
- exporta una presa al teu editor (`litscast project export-nle`) i obre-la;
- deixa-ho sol una estona llarga.

Mira el comptador DROPPED de la pantalla i la barra d'estat. Tots dos haurien
de quedar a 0.

## 4. Quan ho aturis

El desplegable de detalls de la gravació llista cada fitxer amb fotogrames,
perduts i buits. Per comprovar els fitxers:

```sh
cd "<carpeta de la presa>"
for f in *.mov *.mp4; do echo "$f"; ffprobe -v error -show_entries stream=codec_type,codec_name,width,height,r_frame_rate,duration -of compact "$f"; done
```

A cada fitxer, la durada del vídeo i la de l'àudio han de coincidir, i la del
programa ha de coincidir amb el temps gravat (menys les pauses).

## 5. Recuperació d'errors (10 minuts)

1. Inicia una gravació, espera 30 s i mata el motor amb l'Administrador de
   tasques (`litscastd.exe`). Torna a obrir l'aplicació: diu que la presa es va
   interrompre, i els fitxers es reprodueixen fins a uns dos segons abans de
   la mort.
2. Repeteix-ho, però pausa primer i mata mentre està en pausa. La nota diu que
   la longitud recuperable és desconeguda; els fitxers es reprodueixen fins a
   uns dos segons abans de la pausa.
3. Tanca l'aplicació mentre grava: pregunta abans d'aturar-la.

## 6. Quan alguna cosa va malament

**Ajuda › Informa d'un error…** crea un informe: un cos d'incidència de GitHub
i un zip amb els registres i les dades del sistema, sense les claus ni els
tokens. Revisa la previsualització i prem **Envia l'informe**: obre la
incidència al GitHub i puja el zip de manera privada. No s'envia res fins que
prems **Envia l'informe**.

## Què és una passada bona

- la retransmissió arriba en directe i es manté estable;
- cada fitxer es reprodueix i el seu àudio i vídeo van sincronitzats;
- les proves d'error recuperen el que diu aquest document;
- els fluxos de treball anteriors funcionen sense sorpreses.
