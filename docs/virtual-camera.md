# Càmera virtual

La càmera virtual de Litscast encara no està implementada a Windows: cal un
instal·lador signat i un controlador de Media Foundation. Aquesta pàgina
descriu la configuració que ja existeix i el que queda pendent.

## Configuració

La configuració és per **col·lecció d'escenes**:

```toml
[virtual_camera]
target = "program" # program | preview | scene | source | vertical
# scene = "interview" # només per a target = "scene"
# source = "facecam"  # només per a target = "source"
# width = 1920       # posa les dues dimensions, o cap per tenir la mida del llenç
# height = 1080
```

- `target = "vertical"` mostra el programa del llenç vertical (1080×1920 per
  defecte). Cal que el llenç vertical existeixi.
- Una configuració invàlida diu el camp i les opcions vàlides.
- Atura la càmera abans de canviar-ne la configuració o de canviar de
  col·lecció o perfil.

## Ordres

`litscast vcam start|stop|status [--json]` controla la càmera virtual.
L'API i MCP fan servir `virtual_camera_start`, `virtual_camera_stop` i
`virtual_camera_status`. `status.virtual_camera` i els esdeveniments
`virtual_camera` informen de l'estat, el format, els fotogrames i els errors.

## Pendent

- Controlador de càmera virtual per a Media Foundation, amb instal·lador
  signat.
- Provar-ho amb aplicacions reals (Zoom, Teams, Meet, OBS) en un Windows net.
- Actualitzar el paquet de Windows quan hi sigui.
