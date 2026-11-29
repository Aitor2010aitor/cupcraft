# Controlar cupcraft con una IA (MCP)

cupcraft lleva un servidor **MCP** integrado. Con la aplicación abierta, cualquier asistente compatible (Claude Code, Claude Desktop, etc.) puede crear proyectos, importar medios, cortar, poner efectos, croma, quitar fondos… sin tocar el ratón.

> **Para los perezosos:** pásale este archivo a tu IA y dile "controla cupcraft". Con esto tiene todo lo necesario.

## 1. Conexión

- Abre cupcraft. Al arrancar escucha **solo en tu PC** (`127.0.0.1`).
- URL: `http://127.0.0.1:3011/mcp` (si el 3011 está ocupado usa el siguiente libre: 3012… hasta 3030).
- Transporte: HTTP con JSON-RPC (Streamable HTTP, respuestas JSON). Peticiones de navegador con `Origin` ajeno se rechazan.

### Registrarlo

Claude Code:

```powershell
claude mcp add --transport http cupcraft http://127.0.0.1:3011/mcp
```

Claude Desktop / otros clientes (JSON):

```json
{ "mcpServers": { "cupcraft": { "type": "http", "url": "http://127.0.0.1:3011/mcp" } } }
```

## 2. Reglas para la IA

1. Empieza siempre con `get_state` (pantalla, proyecto, pistas, clips, cabezal).
2. Si no hay proyecto: `list_projects` + `open_project`, o `create_project`.
3. Los tiempos van en **segundos**. Los ids salen de `get_state`, `list_media` y de las respuestas de cada herramienta.
4. `import_media` necesita una **ruta absoluta**; importa en segundo plano → consulta `list_media` unos segundos después.
5. Cada herramienta guarda el proyecto; `undo`/`redo` funcionan sobre los cambios hechos.

## 3. Herramientas

| Grupo | Herramienta | Qué hace |
|---|---|---|
| Estado | `get_state`, `list_projects`, `open_project`, `create_project`, `save` | Proyecto y estado general |
| Medios | `list_media`, `import_media`, `add_media_to_timeline` | Biblioteca y línea de tiempo |
| Texto | `add_text` | Clip de texto (`content`, `start`, `duration`) |
| Efectos | `list_effects`, `add_effect`, `set_clip_effect` | Efectos de panel (capa de ajuste) y de biblioteca (por clip) |
| Clips | `get_clip`, `update_clip`, `split`, `delete_clip`, `duplicate_clip`, `move_clip`, `trim_clip`, `select_clip` | Edición de clips |
| Carriles | `add_track`, `remove_track`, `set_track` | Añadir (`video`/`audio`/`text`/`overlay`), eliminar, renombrar, silenciar, ocultar, bloquear, subir/bajar (`move` -1/1) |
| Croma | `set_chroma_key` | Pantalla verde: `active`, `color` (#00ff00), `strength`, `shadow`, `feather`, `cleanup` (0-100) |
| Fondo | `remove_background` | Elimina el fondo sin modelo (detecta el color por los bordes o usa `color`) |
| Velocidad | `set_speed` | `speed`, `curve` (none, montage, hero, bullet, cut, flashIn, flashOut), `fx` (none, flash, motion, fade, zoom, alcohol) |
| Vídeo básico | `set_clip_switch` | `aiRemove` (desenfoque de zona), `enhanceQuality`, `aiExpand`, `denoise`, `stabilize`, `opticalFlow`, `lighting`, `autoFrame`, `flickerRemove`, `aiMotion`, `cameraTracking`, `blurMotion`, `aiRemix`, `eyeContact`, `lipSync` |
| Reproducción | `seek`, `play`, `pause`, `set_tool`, `undo`, `redo` | Cabezal y herramientas |

## 4. Ejemplo: quitar un croma verde

1. `get_state` → localiza el `clip_id` del vídeo.
2. `set_chroma_key` `{ "clip_id": "...", "active": true, "color": "#00ff00", "strength": 45, "feather": 25 }`
3. Pon otro vídeo en un carril inferior (`add_track` + `move_clip` con `track_id`) para ver el resultado.

## 5. Ejemplo: montaje rápido

1. `create_project` `{ "name": "Demo" }`
2. `import_media` `{ "path": "C:\\Videos\\clip.mp4" }` → espera y `list_media`
3. `split` `{ "time": 4 }` · `set_speed` `{ "clip_id": "...", "curve": "montage" }`
4. `add_text` `{ "content": "Hola", "start": 0, "duration": 3 }`
5. `save`

## 6. Solución de problemas

- *No conecta*: comprueba que cupcraft está abierto y prueba otro puerto (3012…).
- *"No hay proyecto abierto"*: usa `open_project` o `create_project`.
- *Cambios que no se ven*: llama a `seek` para refrescar el fotograma.
