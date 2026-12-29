# Multiestudi

Dues funcions per fer un directe entre diversos ordinadors amb Litscast a la
mateixa xarxa local.

## Sincronitzar escenes, fonts i so (mestre i seguidor)

L'ordinador **mestre** controla el directe. El **seguidor** copia els canvis
del mestre: canvi d'escena, mostrar o amagar fonts i silenciar o canviar el
volum de les fonts de so. Els dos ordinadors han de tenir les mateixes escenes
i fonts, amb els mateixos noms o identificadors.

1. Al mestre, activa el servidor obs-websocket i apunta l'adreça i la
   contrasenya:

   ```sh
   litscast websocket enable --bind 0.0.0.0
   ```

2. Al seguidor, executa el sincronitzador amb l'adreça del mestre:

   ```sh
   litscast studio follow --master 192.168.0.16:4455 --password CONTRASENYA
   ```

   El seguidor aplica l'estat actual del mestre en connectar i després cada
   canvi. Si es perd la connexió, torna a provar sol (2 s, 4 s, 8 s fins a
   15 s). Deixa'l en marxa mentre dura el directe; amb Ctrl-C s'atura.

Si el mestre té el setup obert a la interfície, els canvis d'escena, de
visibilitat de fonts i d'àudio arriben al seguidor. Els canvis fets per API o
per pautes també hi arriben.

## Retransmissió conjunta de diversos estudis

El mestre rep cada altre estudi com una font `stream` amb so i la barreja a
l'escena que vulgui; després retransmet el programa a les plataformes.

1. Cada estudi convidat retransmet el seu programa cap al mestre amb una
   destinació SRT (`srt://192.168.0.16:19000`). El mestre escolta el port SRT
   amb un receptor, per exemple `ffmpeg` o un altre programa SRT.
2. Al mestre, afegeix una font `stream` per a cada convidat:

   ```toml
   [[sources]]
   id = "convidat"
   kind = "stream"
   url = "srt://192.168.0.16:19000"
   args = ["-hide_banner", "-loglevel", "error", "-i", "{url}",
           "-f", "rawvideo", "-pix_fmt", "rgba", "-s", "1920x1080", "-r", "30", "-",
           "-vn", "-f", "s16le", "-ar", "48000", "-ac", "2", "pipe:2"]
   width = 1920
   height = 1080
   fps = 30
   receive_audio = true
   audio_channels = 2
   ```

   Posa la font a l'escena del programa i afegeix el seu identificador a
   `recording.program.audio` (i a la llista de so de la retransmissió) perquè
   el so del convidat surti al programa.
3. El mestre retransmet amb les destinacions i escenes que ja tingui
   configurades, o amb `litscast stream start` i les llistes de destinacions
   del setup. Cada estudi pot tenir el seu propi `studio follow` per copiar
   els canvis d'escena i de so del mestre.

La font `stream` es reconnecta sola si un convidat cau i continua mostrant
l'últim fotograma mentre espera.
