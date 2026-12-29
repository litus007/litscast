# Instal·lació

## Windows

1. Descarrega `Litscast-…-windows-x64-setup.exe` de
   [Versions](https://github.com/anomalyco/litscast/releases) i executa'l.
2. L'instal·lador encara no està signat: SmartScreen mostra un avís. Tria
   **Més informació** i **Executa igualment**.
3. Segueix la pantalla de benvinguda per triar les fonts.

Cal Windows 11 o Windows 10 de 64 bits. La primera vegada que graves, Windows
demana accés a la càmera, al micròfon i a la captura de pantalla.
`litscast permissions` mostra què està concedit i què has de fer per a la
resta.

L'aplicació ja porta el motor (`litscastd`) a dins. Les mateixes ordres es
poden fer des de la línia d'ordres:

```sh
litscast --version
litscast doctor        # permisos, codificadors, dispositius i disc
litscast --help
litscast mcp           # servidor MCP per a agents
```

L'app, la CLI i MCP comparteixen el mateix motor i la mateixa configuració.

## Actualitzacions

Litscast es comprova les actualitzacions un cop al dia amb WinSparkle i
pregunta abans d'instal·lar. Una actualització no s'instal·la mentre es grava,
es retransmet o s'exporta: espera, atura el motor i torna a obrir l'aplicació
amb la versió nova.

## Desinstal·lar

Desinstal·la Litscast des de **Configuració › Aplicacions** de Windows o amb
l'entrada **Desinstal·la Litscast** del menú Inici. Les gravacions i les
configuracions no s'esborren: són a la carpeta de vídeos de l'usuari i a la
carpeta de dades de Litscast (`%APPDATA%\Litscast`).

## Android

L'aplicació d'Android és a la carpeta `android/` del repositori. Vegeu
[Android](android.md) per compilar-la i instal·lar-la.
