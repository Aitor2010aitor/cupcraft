// Catálogo de transiciones del motor WebGL (transitions-gl.js).
// Una por línea: nombre | duración recomendada (s) | categoría | receta.
// Las recetas son propias; la gramática está explicada en transitions-gl.js.

const CATEGORY = {
  T: 'Tendencia',
  N: 'Navidad y Año Nuevo',
  C: 'Clásicas',
  B: 'Básicas',
  M: 'Máscara',
  S: 'Deslizar',
  K: 'Cámara',
  3: '3D',
  D: 'Distorsión',
  G: 'Falla',
  L: 'Luz',
  F: 'Desenfocar',
  P: 'Fotos y pantallas',
  X: 'Bombazos',
};

const DATA = `
Aluvión de confeti|2|X|m-lin:90 soft:.08 p-confetti:fall,multi,8,.7
Carrera fantasma|2|T|trail:180 s-dir:0,.25
Transición de barra con glitch|3|G|m-rows:12,1 soft:.02 w-slices:14,.3 l-bars:18 s-rgb:.03
Segmento RGB|1|G|strips:7,0,1 s-rgb:.05
Cubos deslizantes|2|3|tiles:4,0,d
Falla de video|3|G|w-slices:20,.35 s-rgb:.04 l-static:.5 l-lines:.4
Zoom de caja dorada|1.5|L|m-rect e:ffc940,.05 p-spark:twinkle,ffd76a,7,.8
Transición de destello dorado|2|L|l-flash:ffdf8a,.9,3 p-spark:twinkle,ffd76a,6,.9 l-glow:1.5,ffc040
Explosión de píxeles RGB|2|G|m-gridc:16 soft:.03 s-rgb:.06 p-pixel:burst,multi,8,.6
Barrido de panel doble|2|S|cover:plain,f2f2f2,222222,0
Explosión de chispas|2|X|m-circ soft:.06 e:ffb347,.04 p-spark:burst,ffcf7a,5,1 l-flash:ffe6b0,.5,6
Impacto del portal|2|X|m-circ soft:.02 e:7a5cff,.07 w-swirl:6 l-ring:b49bff,2 w-shake:.03
Plan de código|2|G|m-cols:34,0 soft:.02 e:38ff8e,.05 l-scan:38ff8e,90,70
Reducir y ampliar|2|K|zback:1.6 s-zoom:.5
Cubo destrozado|2|3|shatter:5,.6 w-shake:.03
Fan de las fotos|2|P|fan:.3
Giro de tarjeta de foto|2|P|cardflip:1,.14
Desfase con ajuste|2|G|cut w-blocks:6,.25 s-rgb:.05
Patito cayendo|2|T|g:🦆 m-lin:90 soft:.05 p-glyph:fall,,4,.9
Carrera de recortes|1.2|S|strips:9,0,1 s-dir:0,.2
Vista de cámara|2.9|K|zin:.7 l-cam s-gauss:.02
Lluvia de fuegos artificiales|2|X|xf l-firework:multi,9 l-dip:05060f,.45
Comparación|1.2|M|m-lin:0 soft:.002 e:ffffff,.006
Enfoque láser|2|L|m-circ:0,0 inv soft:.02 e:ff3344,.02 l-laser:ff3344
Espiral mareante|2|D|mid w-swirl:11,1.2 s-spin:.5
Onda arcoíris|2|L|m-wave:0,9,.12 soft:.05 e:multi,.1
Lágrima de Navidad|1.97|N|m-tear:0 soft:.008 e:ffffff,.03 p-snow:fall,fff,9,.5
Cambio con giro de teléfono|2.47|P|phone:1.57,0
Orden de píxeles|2|G|m-cols:90,0 soft:.02 w-melt:60,.5
Barrido de anillo verde|2|M|m-circ soft:.01 e:3dff8a,.05 l-ring:3dff8a,2
Sacudida retro|2|K|cut w-shake:.14,20 l-film l-sepia
Apertura de tarjeta de interfaz|2|P|window:270,1c2430
Dispersión|.8|M|tilesout:14,r,1
Limpieza de goteo morado|2|M|m-drip:9 soft:.01 e:9b4dff,.05
Giro en espiral|2|M|m-spiral:4 soft:.02
Deslumbramiento rápido|1.5|L|mid l-flash:ffffff,1,2 l-glow:3 s-zoom:.4
Problema con la TV|1|G|cut w-tv:2 l-static:.7 l-lines:.5
Deformación de frecuencia|1.9|D|mid w-wave:60,.05 w-wave:9,.04 s-rgb:.02
Alma que regresa|2|T|echo:.2 l-glow:1.2
Figura de caramelo|2|M|g:🍬 cover:candy,ff5d8f,ffffff,c
Cambio tembloroso|2|K|mid w-shake:.08,26
Reagrupamiento de mosaico|2|M|tilesout:7,r,0
Giro cromático|2|K|spin:3.1416,.8 s-rgb:.06
Intercambio de ilusión|2|D|mid w-kaleido:8
Ruptura cristalina|2|3|m-voroc:8 soft:.02 e:c8f0ff,.03 w-paper:8
Deslizamiento y volteo de Polaroid|2|P|cardflip:1,-.2 s-dir:0,.06
Deslizamiento con desenfoque|1.33|F|whip:180 s-dir:0,.4
Cambio de calor|2|D|xf w-heat:.12 l-tint:ff7a30,.4
Círculo difuminado|2|M|m-circ soft:.22
Rastro agrietado|2|M|m-voro:9 soft:.03 e:ffffff,.02
Volteo plegable|2|3|foldn:4,0
Desplazar y hacer zoom|2|K|push:180 w-zoom:-.35
Copos de píxel|2|G|m-grid:22 soft:.03 p-pixel:fall,ffffff,12,.5
Distorsión rosa|2|D|mid w-liquid:3,.6 l-tint:ff5fa8,.6
Giro de cartas|2|3|flip:0,.9 s-dir:0,.05
Eco deslizante|2|S|trail:0
Barrido de prisma|2|L|m-lin:20 soft:.05 e:multi,.07 s-prism:.14
Rasgado líquido|1.97|M|m-inkl:0,4 soft:.01 e:ffffff,.015 w-liquid:3,.2
Balones con estrella|2|T|g:⚽,⭐ m-star:5 soft:.01 p-glyph:rise,,4,.8
Danza del león|2|N|g:🦁 cover:rays,c81e1e,ffc83d,0
Mosaicos rotados|2|3|tiles:6,0,r
Láser blanco|2|L|m-bar:90 soft:.01 e:ffffff,.03 l-laser:ffffff
Destello LED|2|L|mid l-strobe:ffffff,4,.6 l-lines:.5,60 l-neon:39f,f3c
Onda circular|2|D|m-circ soft:.12 w-ripple:26,.06
Intercambio ojo de pez|2|D|mid w-bulge:1.4
Deformación por presión|1.92|D|mid w-pinch:2.4
Desenfoque RGB deformado|2|F|mid s-gauss:.05 s-rgb:.07 w-liquid:3,.25
Transición de agujero de píxeles|3|G|m-gridc:12 soft:.02
Apertura con desplazamiento|2|S|split:90
Desvanecimiento lento|2|B|xf ease:lin
Distorsión de onda|2|D|mid w-wave:10,.09
Limpiar con escaneo de cinta|2|G|m-lin:90 soft:.01 l-scan:ffffff,90,40 l-lines:.35 w-tv:0
Distorsión líquida|1|D|mid w-liquid:4,.8
Espiral de imagen|2|P|nest:.6,.5
Disolución de hielo|2|M|m-noise:7 soft:.04 e:a8e6ff,.05
Desenfoque granulado|2|F|mid s-grainy:.2
Fragmentación rápida|2|3|shatter:11,.3
Onda doble|2|D|mid w-wave:8,.07,1
Barrido espiral azul|2|M|m-spiral:3 soft:.02 e:3f8cff,.05
Lavado de tinta en blanco y negro|2|M|m-ink:3 soft:.03 l-gray
Arco de llama|2|X|m-curve:270,.6 soft:.03 e:ff7a1a,.07 l-fire:ff3a00,ffd34a,.7
Amplificar eco|2|K|echo:.3 s-zoom:.15
Barrido en V|2|M|m-vee:0 soft:.005
Grumos de tinta|2|M|m-ink:9 soft:.015 e:101014,.02
Caída de fichas|2|M|tilesout:9,y,0
Deslizamiento de Polaroid|2|P|card:180,.16,.04,.11
Desvanecer tira hacia abajo|2|M|m-blinds:8,90,.6 soft:.1
Señor digital|2|G|cover:digital,0b1a12,38ff8e,0
Pulso de anillo|2|L|m-circ soft:.03 l-ring:ffffff,3 w-pulse:.08,4
Latigazo hacia abajo|2|K|whip:90 s-dir:90,.45
Explosión de dinamita|2|X|g:🧨,🧨,💥,💥 cut l-glyph:2,.7 l-flash:ffb040,.6,8 w-shake:.1
Impulsos de halo|2|L|mid l-ring:ffe2a0,4,22 l-glow:1.6
Pasar página con líneas|2|3|curl:0
Amor dividido|2|M|m-heart soft:.01 e:ff4d7d,.04 p-heart:rise,ff5d8f,7,.6
Deformación por cizalla|2|D|mid w-shear:1.6 s-dir:0,.12
Giro líquido|2|D|mid w-swirl:6 w-liquid:3,.35
Giro líquido suave|2|D|xf w-swirl:3,.8 w-liquid:2,.25
Deformación de gel rosa|2|D|m-inkl:0,3 soft:.02 e:ff6fb5,.08 w-liquid:3,.3
Al revés|2|K|spin:3.1416,.4
Estallido de porciones|2|M|m-clock:6 soft:.01 w-zoom:.2
Distorsión de parpadeo|2|G|cut l-strobe:000000,8,.8 w-slices:10,.2
Barrido de línea|2|M|m-lin:0 soft:.004 e:ffffff,.012
Señal de luz|1.97|L|mid l-rays:ffe9b0,5 l-flash:fff4d8,.7,4
Paneo de cámara|2|K|whip:0 s-dir:0,.2
Círculo glitch|2|G|m-circ soft:.005 e:00f0ff,.02 w-slices:18,.2 s-rgb:.04
Barrido de doble abanico|2|M|m-fan:2 soft:.01
Arcoíris etéreo|2|L|xf l-rainbow:.6,1 l-glow:1.4 s-gauss:.03
Chasquido de látigo|2|K|whip:180 s-dir:0,.6 w-shear:.4
Recuerdos en movimiento|1|P|stack:4 l-sepia
Fractura del sistema|2|G|shatter:7,.2 s-rgb:.05 l-bars:14
Portada de mosaico|2|M|m-gridd:7,45 soft:.01
Barrido de anillo de fuego|2|X|m-cloud:7 soft:.02 e:ff6a1a,.07 l-ring:ffb347,1,20
Caída de cuadrícula de píxeles|2|G|m-gridd:14,90 soft:.02
Deslizar máscara plegable|2|S|foldn:6,0
Barrido de celdas de cuadrícula|2|M|m-gridd:9,0 soft:.01
Desenfoque de teletransporte|2|F|mid w-stretch:.05,1.6 s-dir:90,.35 l-flash:9fe8ff,.4,6
Rodar hacia arriba|1|K|roll:1,0 s-dir:90,.25
Errores con bloques|2|G|cut w-blocks:9,.5 s-rgb:.04
Cinta con falla RGB|2|G|cut w-tv:2 s-rgb:.07 l-lines:.4 l-grain:.5
Vidrio roto|2|3|shatter:6,.9 l-flash:ffffff,.4,10
Teletransporte de bloque rosa|2|G|m-grid:10 soft:.02 e:ff5fb0,.06 w-blocks:7,.2
Desplazamiento RGB|2|G|mid s-rgb:.14
Transición con agitación|2|K|mid w-shake:.12,24 s-dir:30,.12
Mancha de corazón|2|M|m-heart soft:.06 e:ff3b6b,.06 w-liquid:4,.12
Caída de dimensión|2|3|layback:1 s-dir:90,.08
Barrido de color con franjas|2|S|cover:candy,ff8a3c,3c6bff,0
Deformación ondulada RGB|2|D|mid w-wave:12,.08 s-rgb:.06
Despliegue de papel|2|3|foldn:4,1
Espiral difusa|2|F|m-spiral:3 soft:.18 s-gauss:.03
Disolución de píxeles|3|G|m-grid:26 soft:.01
Expansión central|2|M|m-bar:0 soft:.01
Volteo de obturador|2|K|iris:7
Intercambio flotante|2.9|3|orbit:1
Apilado sin fin|2|P|stack:8
Fusión cromática|2|G|xf s-rgb:.08,45
Transición de mancha suave|2|M|m-ink:3 soft:.14
Expansión de luz|2|L|m-circ soft:.14 e:fff3cf,.16 l-glow:1.4
Volteo de cuartos|2|M|m-quart soft:.01
Escaneo plateado|2|L|m-lin:20 soft:.02 l-scan:dfe8f2,20,26
Estática con errores|2|G|cut l-static:1 w-slices:22,.25
Fundido cruzado giratorio|2|K|xf w-tilt:.5
Transición escalonada|2|M|m-cols:9,0 soft:.004
Flujo de profundidad|2|3|thru s-zoom:.3
Estiramiento inclinado|2.9|D|stretch:180,5 w-shear:.5
Eco retorcido|2|D|echo:.16,.25
Voltear distorsionado|2|D|flip:0,.6 w-liquid:3,.3
Explosión de cubo de confeti|2|X|cube:180 p-confetti:burst,multi,6,.8
Vórtice de píxeles|2.96|G|m-gridc:18 soft:.02 w-swirl:5 w-pixel:30
Pulsar núcleo|2|K|mid w-pulse:.35,5 l-glow:1
Desenfoque palpitante|2|F|mid w-pulse:.2,6 s-zoom:.6
Línea de slime|2|M|m-drip:7 soft:.006 e:6dff3d,.05
Rizo diagonal|2|3|curl:45
Destello de tinta negra|2|M|m-ink:4 soft:.02 e:000000,.02 l-dip:000000,.7
Deslizamiento de ladrillos|2|S|cover:bricks,a8472f,e8d6c4,0
Calor abstracto|2|D|xf w-liquid:2,.5 l-duo:2a0845,ff9a3c,.8
Barrido de nieve difusa|2|N|m-inkl:0,4 soft:.1 e:ffffff,.12 p-snow:left,fff,9,.6
Intercambio de mosaico|2|3|tiles:8,1,c
Distorsión de neón sísmica|2|G|mid w-wave:40,.05 w-shake:.05 l-neon:39f,f3c
Onda de calor|2|D|m-lin:270 soft:.1 w-heat:.12
Molinillo dibujado|2|M|m-clock:8 soft:.006 e:ffffff,.02
Visita al pasado|2|C|xf l-sepia l-film l-vig:.7
Luces de árbol|2|N|g:🎄 xf p-bokeh:twinkle,multi,5,.8 l-glyph:1,.6
Barrida de renos|2|N|g:🦌 m-lin:0 soft:.06 e:ffffff,.06 l-glyphx:.62,1,.05,-1 p-snow:right,fff,9,.5
Barrido de bola de nieve|2|N|m-cloud:8 soft:.03 e:ffffff,.08 p-snow:burst,fff,6,.7
Transición de nieve hexagonal|2|N|m-hexc:7 soft:.02 e:d6f1ff,.04 p-flake:fall,fff,5,.8
Adorno de vidrio|2|N|m-circ soft:.01 e:e8f6ff,.03 w-bulge:.8 p-spark:twinkle,fff,6,.8
Zoom de corona|2|N|g:🎄,🎁,⭐,🔔 m-circ soft:.03 e:2f9e4f,.12 p-glyph:vortex,,4,.8
Limpieza de Navidad|2|N|g:🎅 cover:candy,c8202f,ffffff,20
Barrido de nieve|2|N|m-inkl:0,6 soft:.03 e:ffffff,.08
Sandalia deslizante roja|2|S|g:🩴 cover:plain,d81f2a,ffffff,180
Expansión de fuegos artificiales|2|N|m-burst:18 soft:.03 e:ffcf6a,.06 l-firework:multi,5
Giro de tira de película|2|P|roll:0,1
Giro de Papá Noel|2|N|g:🎅 spin:6.2832,.5 l-glyph:1,.7
Bola de nieve|2|N|globe p-snow:fall,fff,9,.5
Portada escarchada|1.5|N|m-flake soft:.1 e:dff5ff,.1 s-gauss:.03
Explosión circular|2|N|m-circ soft:.01 e:ffd24a,.04 p-confetti:burst,multi,6,.7
Cambiar año|2|N|push:270 p-spark:twinkle,ffd76a,6,.8 l-flash:ffe9a8,.5,5
Explosión de sombrero de fiesta|2|N|g:🥳,🥳,🎉,🎉 cut l-glyph:2,.7 p-confetti:burst,multi,5,.8
Avalancha de nieve|2|N|cover:snow,ffffff,cfe6f5,90
Deriva de copos de nieve|2|N|xf p-flake:left,fff,5,.8
Abanico de fotos|2|P|fan:.42
Transición de adorno|2|N|g:🔴,🟢,🟡,⭐ m-lin:90 soft:.04 p-glyph:fall,,4,.7
Espiral de fuegos artificiales|2|N|m-spiral:3 soft:.02 e:ffcf6a,.04 l-firework:multi,6
Limpiar correa tejida|2|N|cover:knit,b3202c,ffffff,0
Oleada de nieve|1.5|N|m-wave:270,9,.1 soft:.03 e:ffffff,.1
Lluvia de galletas|2|N|g:🍪 xf p-glyph:fall,,4,.8
Ventisca|2|N|mid l-fog:f2f9ff,4 p-snow:left,fff,12,.5 w-heat:.04
Tablero de Navidad|2|N|g:🎄 cover:plaid,b3202c,1f7a3d,c
Voltear panel de hielo|1.5|N|tiles:4,0,x l-tint:bfe9ff,.45
Vórtice de nieve|2|N|mid w-swirl:6 p-snow:vortex,fff,10,.6
Voltear foto|2|P|cardflip:1,0
Cortinas a cuadros|1.97|N|cover:plaid,b3202c,ffffff,in
Empuje impreso|2|N|cover:dots,1f7a3d,ffffff,180
Ráfaga de nieve|2|N|whip:180 s-dir:0,.3 p-snow:left,fff,10,.6
Desenfoque de nieve|1.5|N|mid s-gauss:.07 p-snow:fall,fff,7,.8
Cortinas de terciopelo|2|N|cover:velvet,a0101c,ffffff,in
Ruleta de fotos de Navidad|2|N|screens:3,1,8f1420 p-snow:fall,fff,9,.5
Montículo de nieve|1.5|N|cover:snow,ffffff,d8ebf7,270
Niebla de nieve ascendente|1.5|N|m-inkl:270,3 soft:.12 l-fog:ffffff,3,.9
Barrido de copos de nieve|2|N|m-lin:0 soft:.08 p-flake:right,fff,4,.9
Barrido de fuegos artificiales|2|N|m-lin:0 soft:.05 e:ffcf6a,.06 p-spark:right,ffd76a,5,1
Espray de confeti|2|N|m-lin:0 soft:.08 p-confetti:right,multi,7,.8
Muñeco de nieve sorpresa|2|N|g:⛄ m-circ soft:.03 e:ffffff,.06 l-glyph:1,.75
Barrido con pala|1.5|N|g:⛄ cover:snow,f4faff,c5ddea,0
Nieve dispersa|2|N|m-noise:6 soft:.05 e:ffffff,.07 p-snow:fall,fff,9,.6
Barrido con brillo|1.5|N|m-lin:0 soft:.04 e:ffe9b0,.07 p-spark:right,fff,5,.9
Barrido de ventisca|1.5|N|m-inkl:180,5 soft:.08 l-fog:ffffff,5,.6 p-snow:left,fff,11,.6
Ruleta de Año Nuevo|2|N|roll:1,0 p-spark:twinkle,ffd76a,6,.8
Barrido de tormenta de nieve|2|N|m-inkl:0,8 soft:.06 e:ffffff,.1 p-snow:right,fff,12,.6
Portada nevada|2|N|m-cloud:9 inv soft:.05 e:ffffff,.1 p-snow:fall,fff,8,.6
Abrir regalo|2|N|g:🎁 cover:dots,c8202f,ffd24a,in
Expansión de fuego|1.5|X|m-cloud:9 soft:.03 e:ff6a1a,.09
Panel de nieve que se limpia|1.5|N|m-tear:20 soft:.03 e:ffffff,.08
Cuenta regresiva del año|2|N|g:3,2,1,🎉 mid l-glyph:4,.7 l-dip:000000,.35
Giro de cubo de nieve|1.5|N|cube:180 p-snow:fall,fff,9,.6
Transición de sobre|2|N|g:💌 cover:paper,e9d3b0,ffffff,270
Onda explosiva de nieve|2|N|m-circ soft:.06 e:ffffff,.1 p-snow:burst,fff,5,.8 w-ripple:20,.04
Remolino de copos de nieve|2|N|xf p-flake:vortex,fff,5,.8
Barrido de adorno|2|N|g:🔴 m-lin:0 soft:.02 e:ffd24a,.02 l-glyphx:.6,1,0
Corte diagonal|2|M|m-lin:35 soft:.003 e:ffffff,.012
Portada de globo|1.97|N|g:🎈 m-lin:270 soft:.05 p-glyph:rise,,4,1
Limpiar ventana congelada|2|N|m-brush:5,.2 soft:.03 e:dff5ff,.05 s-gauss:.03
Manto nevado|1.5|N|cover:snow,ffffff,e3f1fa,90 p-snow:fall,fff,10,.5
Barrido doble de fuegos artificiales|2|N|m-bar:0 soft:.05 e:ff7ac8,.06 l-firework:multi,7
Destello de fuegos artificiales|2|N|mid l-flash:ffffff,.8,5 l-firework:multi,8
Deslizar para borrar|2|M|m-lin:180 soft:.03
Transición pixel dorado|2|L|m-grid:16 soft:.02 e:ffc940,.07 p-pixel:rise,ffd76a,10,.5
Intercambio de fotos de nieve|2|N|card:180,.16,.04,.11 p-snow:fall,fff,8,.5
Acumulación de nieve|2|N|m-wave:270,5,.12 soft:.02 e:ffffff,.12 p-snow:fall,fff,9,.6
Empuje de copo de nieve|1.5|N|push:180 p-flake:left,fff,4,.9
Rodillo de azulejos|1.5|3|tiles:5,1,y
Explosión de globos|2|N|g:🎈,💥,🎈,🎉 cut p-glyph:burst,,4,1 l-flash:ffffff,.5,8
Explosión de fuegos artificiales|2|N|mid l-firework:multi,12 l-dip:000010,.6
Impacto de bola de nieve|2|N|m-cloud:10 soft:.02 e:ffffff,.07 w-shake:.05 p-snow:burst,fff,5,.9
Montón de nieve|2|N|m-curve:270,-.4 soft:.04 e:ffffff,.12 p-snow:fall,fff,9,.6
Fotos giratorias|2|P|nest:.55,.9
Destello dorado|2|N|mid l-flash:ffd76a,1,2.5 p-spark:burst,fff0b0,5,1
Chispa verde|2|N|mid p-spark:burst,5dff8a,4,1 l-flash:b8ffc8,.5,6
Intercambiar desgarro de envoltura|2|N|cover:paper,c8202f,ffd24a,20
Esparcir copos|2|N|m-noise:5 soft:.06 p-flake:burst,fff,4,.9
Lluvia de chispas|2|N|xf p-spark:fall,ffd76a,6,.9
Salto de pan de jengibre|2|N|g:🍪,⭐ m-lin:0 soft:.04 l-glyphx:.55,1,.12
Rayos de cuenta regresiva|2|N|g:3,2,1,⭐ mid l-rays:ffd76a,7 l-glyph:4,.65
Transición de barrido de marco|2|P|m-rect inv soft:.004 e:ffffff,.02
Anillo de nieve creciente|2|N|m-circ soft:.05 e:ffffff,.09 p-flake:zoom,fff,5,.8
Cuenta regresiva digital|1.5|N|g:3,2,1,0 cut l-glyph:4,.7 s-rgb:.04 l-lines:.4
Caída de copos de nieve|2|N|m-lin:90 soft:.12 p-flake:fall,fff,5,.8
Caída de copos grandes|2|N|xf p-flake:fall,eaf8ff,3,.9
Floración de copos de nieve|2|N|m-flake soft:.02 e:dff5ff,.04
Explosión de pétalos|2|X|m-cloud:6 soft:.08 p-petal:burst,ff9cc0,4,1
Lluvia de confeti|2|N|xf p-confetti:fall,multi,8,.7
Estallido pirotécnico|2|N|m-burst:24 soft:.05 l-firework:ffd76a,8 l-flash:fff0c0,.5,6
Chispas doradas|2|N|mid p-spark:burst,ffd24a,4,1 p-dust:rise,ffd24a,10,.8
Copos de nieve cayendo en diagonal|2|N|m-lin:125 soft:.1 p-flake:left,fff,6,.7
Explosión de nieve|1.5|N|mid l-flash:ffffff,.9,3 p-snow:burst,fff,4,1
Barrido de sombra|2|M|m-lin:0 soft:.14 l-dip:000000,.45
Borrado de película|.8|M|m-lin:0 soft:.02 l-film l-scan:ffcf90,0,18
Zoom por cortes|2|K|cut w-pulse:.5,6
Panel emergente|2|P|panels:4,.35,ffffff
Destello con zoom|2|L|zin:1.6 s-zoom:.6 l-flash:ffffff,.8,5
Revelación con corte|2|S|split:35
Destello II|.6|L|xf l-flash:ffffff,.8,2
Quemado|2|X|m-noise:4 soft:.015 e:ff7a1a,.05
Zoom falso|2|K|zback:-.45
Oleada de calor|1.97|D|m-wave:270,8,.1 soft:.05 w-heat:.1 l-tint:ff8a3c,.3
Barrido ardiente|2|X|m-inkl:0,6 soft:.02 e:ff6a1a,.08 l-fire:ff3a00,ffd34a,.6
Sustituido|2|P|window:180,20262d
Reducción de brillo y deslizamiento|2|S|slide:180 l-dip:000000,.5
Deslizamiento con calor|2|S|push:180 w-heat:.08 l-leak:ff8a3c,ff3c6e
Fusión con golpe|2|K|mid w-pulse:.4,3 w-shake:.06 l-flash:ffffff,.4,8
Corte de cómic|.8|T|panels:3,.5,000000 l-poster:4
Revelación de teléfono|2|P|phone:0,0
Barrido de destello|1.97|L|m-lin:20 soft:.06 l-flare:bfe2ff l-scan:ffffff,20,22
Estiramiento a la izquierda|2|D|stretch:180,9
Deslizamiento con dedo|2|S|g:👆 push:270 l-glyph:1,.35
Burbujas desenfocadas|1|F|mid s-gauss:.07 p-bokeh:rise,multi,4,.9
Retroceso rápido|2|K|zout:2.4 s-zoom:.6
Deslizamiento hacia fuera|2|S|reveal:180
Escaneo con recorte|1|L|m-lin:90 soft:.003 l-scan:7fe9ff,90,60
Cierre de panel|2|S|splitj:0
Bola de papel|.7|T|crumple
Búsqueda de película|2|P|roll:0,1 s-dir:0,.12 l-film
Aplauso y tirón|2|T|g:👏,👏,👏,✨ whip:0 s-dir:0,.3 l-glyph:2,.5
Deslizamiento y volteo|2|3|flip:1,.8 s-dir:90,.1
Brillo borroso|2|F|xf s-gauss:.06 l-glow:2.2
Movimiento pastel|2|L|xf l-rainbow:.35,.6 l-glow:1 s-gauss:.02
Balanceo con profundidad de campo|1|F|mid w-tilt:.35 s-gauss:.05
Gris de recuerdo|2|C|xf l-gray
Clic para ajustar|2|K|cut w-zoom:.5 l-cam
Zoom deslizante|1.97|K|whip:180 w-zoom:.5 s-dir:0,.25
Niebla roja|2|X|xf l-fog:8a0a14,3 l-vig:.6
Apilar y rotar|2|P|stack:6 w-tilt:.12
Recorte vertical en tiras|2|S|strips:5,1,1
Elige otro|2|P|screens:3,1,0b0d10
Visión inclinada|2|K|spin:.7,.6 s-spin:.3
Luz transitoria|2|L|xf l-leak:ffd08a,ff7a5a
Recorte de cómic|1.03|T|panels:4,-.4,ffd400 l-contrast:2
Cambio de viñeta|2|C|mid l-vig:1 l-dip:000000,.8
Zoom hiperdistorsionado|1.13|D|zin:3 w-pinch:1.5 s-zoom:.7 s-prism:.14
Deslizamiento de cursor|2|S|g:🖱️ m-lin:0 soft:.005 e:ffffff,.01 l-glyphx:.3,.9,0
Brillo dinámico|2|L|mid l-glow:3.2 s-dir:20,.15
Impacto atronador|2|X|cut l-lightning:bcd4ff w-shake:.1 l-flash:dfe8ff,.6,8
Inmersión y rebote|1|K|drop:90
Error distópico|1.53|G|cut w-blocks:7,.45 l-duo:0a0014,ff2a4a,.8 l-static:.4
Selección de mazo|1.97|P|fan:.22
Abrir|.6|B|m-bar:0 soft:.003
Deslizar a la izquierda|.6|B|push:180
Dividir|.6|B|splitj:90
Desvanecimiento oscuro|.6|B|mid l-dip:000000,1
Combinar|.5|B|xf
Cubrir hacia la izquierda|.6|B|slide:180
Sobreponer|.6|B|xf l-glow:1
Voltear|1|3|flip:0,.6
Estrella|.6|M|m-star:5 soft:.003
Girar contra las manecillas del reloj|.6|B|m-clock:1,-1 soft:.004
Flash blanco|.6|L|mid l-flash:ffffff,1,1
Deslizar hacia arriba|.6|B|push:270
Inestabilidad ligera|1.33|K|xf w-shake:.03,14
Desenfocar|.6|F|xf s-gauss:.08
División II|.6|B|splitj:0
Deslizar a la derecha|.6|B|push:0
Deslizar hacia abajo|.6|B|push:90
Girar en sentido de las manecillas del reloj|.6|B|m-clock:1,1 soft:.004
División III|.6|B|split:45
Círculo|.6|M|m-circ soft:.003
Barrido hacia la izquierda|.6|B|m-lin:180 soft:.003
Barrido hacia la derecha|.6|B|m-lin:0 soft:.003
Estroboscópico|.6|L|cut l-strobe:ffffff,5,.9
División IV|.6|B|quad
Desaparición con superposición|2|C|xf w-zoom:.15 ease:lin
Cubrir hacia arriba|.6|B|slide:270
Cubrir hacia la derecha|1|B|slide:0
Voltear II|.6|3|flip:1,.6
Cambio con inclinación|2|3|tilt:.9,.25,.3,.8
Cambio de pantalla|2|P|window:270,2b3a4a
Deslizar|.6|S|slide:180 s-dir:0,.06
Cubrir hacia abajo|.6|B|slide:90
Abrir horizontalmente|.6|B|m-bar:0 soft:.06
Abrir verticalmente|.6|B|m-bar:90 soft:.003
Corazón|.6|M|m-heart soft:.003
Barrido de 180|2|M|m-curve:0,.9 soft:.01
Lado del cubo|1|3|cube:180
Barrido circular|1|M|m-circ inv soft:.003
Barrido hacia arriba|.5|B|m-lin:270 soft:.003
Volteo 3D|2.38|3|flip:2,1
Barrido hacia abajo|.5|B|m-lin:90 soft:.003
Caída hacia atrás|.63|3|layback:1
Aumento en el centro|1|K|grow:1
Círculo II|.6|M|m-oval soft:.003
Apretar|.6|B|squeeze:1
Árbol de Navidad|.7|N|m-tree soft:.004
Instantáneas mate|.47|P|stack:3
Portal quemado|1|X|m-cloud:5 soft:.02 e:ff8a2a,.06 w-swirl:2
Mancha dinámica|.48|M|m-ink:4 soft:.008
Explosión con destello|2|X|mid l-flash:fff0c8,1,3 w-shake:.08 l-rays:ffd08a,8
Escáner láser rojo|1|L|m-lin:90 soft:.004 l-scan:ff2a3a,90,70
Vibración amplificada|1|K|mid w-shake:.2,30 s-zoom:.2
Movimiento y destello|1.24|K|whip:180 s-dir:0,.35 l-flash:ffffff,.8,5
Recorte inclinado|2|S|panels:2,.8,ffffff
Leído en el celular|1.3|P|phone:0,1
Captura cálida|1|L|cut l-flash:ffd9a0,1,3 l-sepia
Puf de chicle|1.07|T|m-cloud:5 soft:.01 e:ff8fc4,.08 w-bulge:.5
Tirar y revelar|2|3|curl:20
Deslizamiento 3D hacia abajo|1.5|3|cube:90
Nieve despejada|1|N|m-cloud:8 soft:.07 p-snow:zoom,fff,9,.6
Rotación y reinicio|1|K|spin:6.2832,.2 s-spin:.5
Recorte dramático|2|S|splitj:35 l-dip:000000,.3
Transformación en colmena|1|M|m-hexc:9 soft:.02
Volteo con doblez|1|3|book
Diapositiva de mosaico|1.17|M|strips:6,1,0
Haz de nave espacial|1.5|L|g:🛸 m-bar:0 soft:.06 e:9dffb0,.08 l-glyph:1,.4
Raspaduras de neón|1.32|L|m-brush:7,.3 soft:.02 e:ff3cc8,.05
Ráfaga de polvo|2|X|m-noise:6 soft:.1 p-dust:burst,e8cfa8,3,1 l-fog:d8c0a0,4,.5
Pliegues de cubo|1.6|3|foldn:8,0
Alejamiento con velocidad|2|K|zout:3 s-zoom:.8
Saltos de instantánea|1.4|P|stack:5 l-flash:ffffff,.4,8
Desenfoque deslumbrante|1.53|F|mid s-gauss:.08 l-flash:ffffff,.7,3
Disolución de superposición negativa|2|C|xf l-neg
Collage rasgado|1.2|T|m-tear:60 soft:.004 e:ffffff,.018
Deslizamiento con zoom|1|S|push:0 w-zoom:.4
Destello de ola de calor|1.5|L|mid w-heat:.1 l-flash:ff9a4a,.8,3
Giro con profundidad de campo|1.4|F|spin:1.57,.8 s-gauss:.04
Oleaje ondulado|1.17|D|push:180 w-wave:9,.06
Estroboscópico blanco|1.67|L|xf l-strobe:ffffff,8,.8
Transición hacia la derecha|.9|S|push:0 s-dir:0,.1
Instantánea con glamur|1|L|cut l-flash:ffffff,1,4 p-spark:twinkle,fff,5,.9
Álbum con forma de esfera|1.8|3|globe
Brillo difuminado|1|L|xf l-glow:2.6 s-gauss:.04
Enfoque borroso|1|F|hold s-gauss:.1
Temblor y reducción|1|K|zback:.6 w-shake:.08
Barrido radiante|1.5|L|m-clock:1,1 soft:.03 e:fff0b0,.05 l-rays:fff0b0,6
Deformación de pesadilla|2|D|mid w-liquid:5,.9 l-contrast:2.5 l-vig:.8
Foto con acercamiento|1.24|P|card:270,.08,.04,.04
Baile cúbico|1.03|3|cube:0,1.1 w-tilt:.2
Superposición de contraste|1|C|xf l-contrast:3.5
Tarjeta 3D|2|3|tilt:1.1,0,0,1.2
Cambio de papel|1|3|curl:0 ease:out
Panorámica triturada|1|S|strips:14,1,1
Desenfoque con ondas|1.17|F|mid w-ripple:22,.05 s-gauss:.05
Explosión descolorida|2|X|mid l-gray l-flash:ffffff,.8,3 w-zoom:.4
Corte de cristal|1.24|D|mid w-ribs:22,.1
Deslizamiento superpuesto|2|S|slide:0 s-dir:0,.06
Cambio de caramelo|1.07|T|m-vee:0 soft:.004 e:ff7ab8,.05
Estiramiento de velocidad|1.04|D|stretch:0,14 s-dir:0,.2
Desenfoque de partículas|2|F|m-noise:9 soft:.1 s-grainy:.12 p-dust:rise,fff,9,.8
Foto con movimiento|1.6|P|card:0,-.12,.04,.11
Cámara de celular|2|P|phone:0,0 l-cam
Destello blanco y rojo|2|L|cut l-flash:ffffff,.9,4 l-strobe:ff1a2a,4,.5
Aparición de tres rectángulos rápidos|2|S|panels:3,0,ffffff
División de cubo|1.23|3|cube:270
Bloques que giran|1|3|tiles:3,0,r
Recuerdo ondulado|1.53|C|xf w-wave:7,.05 l-sepia
Compuerta de portal|1.6|3|door:1 l-glow:.8
Caja anidada|1.6|P|nest:.6,0
Resplandor matutino|1.5|L|xf l-rays:ffdf9a,4 l-glow:1.6,ffdf9a
Desplazamiento hacia abajo|.62|K|whip:90 s-dir:90,.25
Cierre de caja|1|M|m-rect inv soft:.003
Corte de foto|2|P|card:90,.2,.04,.11
Cambio con rebote|1.8|S|push:180 ease:back
Grafiti de luz|.48|L|m-brush:4,.2 soft:.02 e:7affea,.06
Doble imagen en blanco y negro|1|C|dup:0,.2 l-gray
Volteo de tableta|1|P|phone:-.6,0
Llamarada cibernética|1.5|L|mid l-flare:6affff l-neon:0ff,f0f
Desplegable magnético|1.04|S|slide:90 ease:back
Grafiti de luz II|1|L|m-brush:6,-.2 soft:.02 e:ff8af0,.06
Ampliación con cruz|1|M|m-cross soft:.003
Cambio de ventana|.9|P|window:0,30343c
Dispersión arcoíris|2|L|m-noise:5 soft:.06 e:multi,.1
Nota emergente|.73|T|g:📝 mid l-glyph:1,.6
Luz de ensueño retro|1.5|L|xf l-leak:ff9a5a,c060ff l-grain:.3 s-gauss:.02
Impacto difuminado|1.64|F|mid s-zoom:1.1 w-shake:.05
Focos de club nocturno|1.2|L|mid l-laser:multi l-strobe:8a3cff,4,.4
Destello con cambio de plano II|1.6|L|whip:0 s-dir:0,.3 l-flash:ffffff,.9,3
Pliegue central|1|3|foldn:2,0
Temblor borroso|2|K|mid w-shake:.08 s-gauss:.05
Liberación de foco|1.17|F|m-circ soft:.2 s-gauss:.05
Desenfoque con acercamiento|1|F|zin:1.5 s-zoom:.9
Giro con destello|1.32|K|spin:3.1416,.8 s-spin:.9 l-flash:ffffff,.7,4
Giro y destello|1|K|spin:-1.57,.6 l-flash:ffffff,.9,3
Zoom en perforación|1.5|K|thru
Choque hipnótico|1|D|cover:rings,111111,ffffff,c
Enfoque de mazo|1.2|P|fan:.16 s-gauss:.012
Separación|1.5|S|split:90 s-dir:90,.05
Desplazamiento a la derecha|2.43|K|roll:0,0 s-dir:0,.2
Cartas repartidas|2|P|stack:6
Deslizante multilínea|2.34|S|strips:12,0,0
Rotación 3D|1.67|3|orbit:-1
Trazos blancos|1|T|xf l-sketch:ffffff
Cortina hacia abajo|2|S|reveal:90
Transición de ampliación|2|K|grow:0
Recorte vertical|2|S|split:0
Rotación suave|1.1|K|spin:1.57,.5 s-spin:.2
Pulsación verde|1.44|L|mid l-tint:3dff6a,.7 w-pulse:.15,4
Mandíbula de monstruo|1.4|T|jaws:5,101010
Partículas volando|2.37|X|m-noise:10 soft:.04 p-shard:burst,fff,5,.8
Cierre central|1.04|S|splitj:90
Lente hacia arriba|1.67|K|whip:270 w-bulge:.5 s-dir:90,.25
Pantalla de varios niveles|1.17|P|screens:4,1,15181d
Cambio con aparición|1.17|K|grow:1,.4
Luz de ensueño con inclinación|1|L|xf w-tilt:.2 l-glow:2 l-leak:ffc0e0,9ad0ff
Estiramiento horizontal|1.2|D|squish:0
Manchas de orificios|1|M|m-dotsc:12 soft:.01
Pantalla de estrella|1.32|M|m-star:5,.42,2 soft:.005 e:ffe14a,.03
Líneas curvas de TV|2|G|xf w-bulge:.7 l-lines:.5 l-vig:.8 w-tv:0
Viento con pinceladas|1.67|M|m-brush:9,0 soft:.05 s-dir:0,.08
Cubo esponjoso|2|3|cube:180,1.2 ease:back
Volteo desde la esquina|.67|3|curl:-45
Transición con arena|1.7|M|m-inkl:0,14 soft:.03 p-dust:right,e8c890,9,.9
Manchas de película|1.42|C|xf l-film l-leak:ff8a3c,ffd08a
Rotación de capas|1.03|K|echo:.1,.5
Quemado con neón|.6|X|m-noise:5 soft:.015 e:5affd8,.05
Trozo de estrella|1.17|M|m-star:8,.6,3 soft:.005
Signo del dólar|.73|T|g:$ m-glyph soft:.2
Negativos de película|.77|C|roll:0,1 l-neg
Lavado burbujeante|2|T|m-lin:270 soft:.08 p-bubble:rise,cfefff,5,.9
Brillo punteado|1.53|M|m-dots:16,0 soft:.02 e:fff2c0,.04
Destello con cambio de plano|1.64|L|whip:180 s-dir:0,.3 l-flash:ffffff,.9,3
Estiramiento de chicle|1.2|D|stretch:270,7 w-wave:6,.03
Giro con deformación|1.9|D|mid w-swirl:8 w-bulge:.6
`;

const slug = (name) => name
  .normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase()
  .replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');

// El prefijo "gl-" evita choques con los ids de las transiciones 2D.
export const GL_TRANSITIONS = DATA.trim().split('\n').map((line) => {
  const [label, duration, category, recipe] = line.split('|');
  return { id: `gl-${slug(label)}`, label, category: CATEGORY[category], duration: Number(duration), recipe };
});

const BY_ID = new Map(GL_TRANSITIONS.map((item) => [item.id, item]));
export const glTransition = (id) => BY_ID.get(id) || null;
