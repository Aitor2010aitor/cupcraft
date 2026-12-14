//! Línea propia de filtros de cupcraft (puerto de `src/filter-line.js`).
//!
//! Todo el catálogo es nuestro: mezclas de color en CSS con valores propios y,
//! en las categorías `Textura` y `Firma`, los shaders del motor GL. No hay
//! ninguna referencia al catálogo de CapCut.

/// Categorías de la línea, en el orden del panel.
pub const CATEGORIES: [&str; 38] = [
    "Populares",
    "Esenciales",
    "Cine pro",
    "Retro",
    "Vlog",
    "Viaje",
    "Urbano",
    "Boda",
    "Moda",
    "Anime",
    "Cálido",
    "Frío",
    "Blanco y negro",
    "Cine",
    "Analógico",
    "Retrato",
    "Paisaje",
    "Neón",
    "Clima",
    "Textura",
    "Firma",
    "Película",
    "CCD",
    "Noche",
    "Playa",
    "Comida",
    "Mascota",
    "Natural",
    "Cremoso",
    "Digital",
    "Atardecer",
    "Acción",
    "Flash",
    "Navidad",
    "Año nuevo",
    "Y2K",
    "Otoño",
    "Invierno",
];

/// Una entrada de la línea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Filter {
    /// Clave del filtro (se guarda en `clip.filter`).
    pub key: &'static str,
    /// Nombre visible en la tarjeta.
    pub label: &'static str,
    /// Categoría del panel.
    pub category: &'static str,
    /// Receta de color (etalonaje o funciones CSS antiguas); la interpreta
    /// `grade.rs` de la app.
    pub css: &'static str,
    /// Clave del shader GL, si el filtro se pinta con el motor.
    pub gl: Option<&'static str>,
}

/// Constructor constante.
const fn f(
    key: &'static str,
    label: &'static str,
    category: &'static str,
    css: &'static str,
    gl: Option<&'static str>,
) -> Filter {
    Filter { key, label, category, css, gl }
}

/// Filtros con shader GL.
const fn gl(key: &'static str, label: &'static str, category: &'static str, css: &'static str, shader: &'static str) -> Filter {
    Filter { key, label, category, css, gl: Some(shader) }
}

/// Los 476 filtros de la línea, en el mismo orden que los presenta el panel.
pub const FILTERS: [Filter; 476] = [
    // --- Esenciales ---
    f("vivid", "Vívido", "Esenciales", "saturate(1.45) contrast(1.08)", None),
    f("amber", "Ámbar", "Esenciales", "sepia(0.3) saturate(1.2) brightness(1.03)", None),
    f("crystal", "Cristal", "Esenciales", "saturate(0.95) contrast(1.06) brightness(1.06)", None),
    f("sand", "Arena", "Esenciales", "sepia(0.24) saturate(1.05) brightness(1.04) contrast(0.98)", None),
    f("smoke", "Humo", "Esenciales", "saturate(0.7) contrast(1.05) brightness(0.98)", None),
    f("dream", "Ensueño", "Esenciales", "saturate(1.05) brightness(1.12) contrast(0.9) blur(0.3px)", None),
    f("pastel", "Pastel", "Esenciales", "saturate(0.9) brightness(1.1) contrast(0.88)", None),
    // --- Cálido ---
    f("warm", "Cálido", "Cálido", "sepia(0.28) saturate(1.15) hue-rotate(-8deg)", None),
    f("sunset", "Atardecer", "Cálido", "sepia(0.22) saturate(1.4) hue-rotate(-16deg) brightness(1.04)", None),
    f("golden", "Dorado", "Cálido", "sepia(0.38) saturate(1.25) brightness(1.08)", None),
    f("copper", "Cobre", "Cálido", "sepia(0.42) saturate(1.12) contrast(1.06)", None),
    f("honey", "Miel", "Cálido", "sepia(0.45) saturate(1.2) brightness(1.06)", None),
    f("cinnamon", "Canela", "Cálido", "sepia(0.36) hue-rotate(-6deg) contrast(1.05)", None),
    f("dusk", "Poniente", "Cálido", "sepia(0.3) saturate(1.5) hue-rotate(-22deg) brightness(1.02)", None),
    // --- Frío ---
    f("cool", "Frío", "Frío", "saturate(1.1) hue-rotate(12deg) brightness(1.02)", None),
    f("arctic", "Ártico", "Frío", "saturate(0.9) hue-rotate(16deg) brightness(1.1) contrast(0.98)", None),
    f("ocean", "Océano", "Frío", "saturate(1.25) hue-rotate(178deg) brightness(0.98)", None),
    f("teal", "Turquesa", "Frío", "saturate(1.2) hue-rotate(140deg) brightness(1.02)", None),
    f("mint", "Menta", "Frío", "saturate(0.95) hue-rotate(96deg) brightness(1.06)", None),
    f("blizzard", "Ventisca", "Frío", "saturate(0.85) hue-rotate(20deg) brightness(1.1) contrast(1.02)", None),
    f("blueHaze", "Niebla azul", "Frío", "saturate(1.1) hue-rotate(190deg) brightness(1.05) contrast(0.95)", None),
    f("coldShadow", "Sombra fría", "Frío", "hue-rotate(16deg) contrast(1.1) brightness(0.96)", None),
    // --- Blanco y negro ---
    f("mono", "B/N", "Blanco y negro", "grayscale(1) contrast(1.05)", None),
    f("noir", "Noir", "Blanco y negro", "grayscale(1) contrast(1.35) brightness(0.9)", None),
    f("silver", "Plata", "Blanco y negro", "grayscale(1) contrast(0.94) brightness(1.12)", None),
    f("charcoal", "Carbón", "Blanco y negro", "grayscale(1) contrast(1.5) brightness(0.8)", None),
    f("graphite", "Grafito", "Blanco y negro", "grayscale(1) contrast(1.2) brightness(1.02)", None),
    f("deepBlack", "Negro profundo", "Blanco y negro", "grayscale(1) contrast(1.6) brightness(0.85)", None),
    f("snow", "Nieve", "Blanco y negro", "grayscale(1) brightness(1.18) contrast(0.95)", None),
    // --- Cine ---
    f("film", "Película", "Cine", "sepia(0.18) saturate(0.9) contrast(1.12) brightness(0.96)", None),
    f("matte", "Mate", "Cine", "saturate(0.82) contrast(0.88) brightness(1.06)", None),
    f("fade", "Desvanecido", "Cine", "opacity(0.92) saturate(0.75) brightness(1.08)", None),
    f("darkRoom", "Sala oscura", "Cine", "contrast(1.2) saturate(0.9) brightness(0.92)", None),
    f("trailer", "Tráiler", "Cine", "contrast(1.3) saturate(1.15) brightness(0.95)", None),
    f("bleach", "Bleach", "Cine", "contrast(1.15) saturate(0.6) brightness(1.06)", None),
    f("seventies", "Setenta", "Cine", "sepia(0.2) contrast(1.1) saturate(1.1) hue-rotate(-8deg)", None),
    f("anamorphic", "Anamórfico", "Cine", "contrast(1.12) saturate(1.1) hue-rotate(6deg) brightness(1.02)", None),
    // --- Analógico ---
    f("vintage", "Vintage", "Analógico", "sepia(0.5) contrast(0.92) brightness(0.95)", None),
    f("retro", "Retro", "Analógico", "sepia(0.32) saturate(0.85) contrast(0.9) brightness(1.05)", None),
    f("polaroid", "Polaroid", "Analógico", "sepia(0.3) saturate(1.1) contrast(0.92) brightness(1.06)", None),
    f("eightMm", "Ocho milímetros", "Analógico", "sepia(0.4) contrast(1.08) saturate(0.85) brightness(1.02)", None),
    f("reel", "Carrete", "Analógico", "sepia(0.26) contrast(1.05) saturate(0.95)", None),
    f("develop", "Revelado", "Analógico", "contrast(1.1) saturate(1.05) brightness(0.98) sepia(0.12)", None),
    f("underexposed", "Subexpuesto", "Analógico", "brightness(0.9) contrast(1.08) saturate(0.9)", None),
    // --- Retrato ---
    f("rose", "Rosa", "Retrato", "sepia(0.16) saturate(1.2) hue-rotate(324deg) brightness(1.03)", None),
    f("lavender", "Lavanda", "Retrato", "saturate(0.95) hue-rotate(250deg) brightness(1.06)", None),
    f("softSkin", "Piel suave", "Retrato", "saturate(1.08) brightness(1.06) contrast(0.96)", None),
    f("peach", "Melocotón", "Retrato", "sepia(0.2) saturate(1.25) hue-rotate(-10deg) brightness(1.04)", None),
    f("ruby", "Rubí", "Retrato", "saturate(1.3) hue-rotate(-14deg) contrast(1.04)", None),
    f("warmPortrait", "Retrato cálido", "Retrato", "sepia(0.24) saturate(1.12) brightness(1.03)", None),
    // --- Paisaje ---
    f("forest", "Bosque", "Paisaje", "saturate(1.15) hue-rotate(28deg) brightness(0.98)", None),
    f("valley", "Valle", "Paisaje", "saturate(1.2) hue-rotate(12deg) contrast(1.05)", None),
    f("summit", "Cumbre", "Paisaje", "saturate(1.15) brightness(1.06) contrast(1.08)", None),
    f("deepForest", "Bosque profundo", "Paisaje", "saturate(1.25) hue-rotate(30deg) brightness(0.94) contrast(1.06)", None),
    f("desert", "Desierto", "Paisaje", "sepia(0.34) saturate(1.2) brightness(1.04)", None),
    // --- Neón ---
    f("cyber", "Cyber", "Neón", "saturate(1.7) hue-rotate(288deg) contrast(1.18)", None),
    f("infrared", "Infrarrojo", "Neón", "saturate(2) hue-rotate(230deg) contrast(1.1)", None),
    f("magenta", "Magenta", "Neón", "saturate(1.6) hue-rotate(300deg) contrast(1.12)", None),
    f("acid", "Ácido", "Neón", "saturate(1.7) hue-rotate(70deg) contrast(1.1)", None),
    f("plasma", "Plasma", "Neón", "saturate(1.55) hue-rotate(265deg) contrast(1.14) brightness(1.02)", None),
    // --- Clima ---
    f("mist", "Bruma", "Clima", "saturate(0.9) brightness(1.08) contrast(0.94) blur(0.3px)", None),
    f("storm", "Tormenta", "Clima", "saturate(0.8) hue-rotate(196deg) contrast(1.14) brightness(0.9)", None),
    f("drizzle", "Lluvia fina", "Clima", "saturate(0.85) brightness(0.97) contrast(1.05) blur(0.2px)", None),
    f("winterSun", "Sol de invierno", "Clima", "brightness(1.1) saturate(0.92) hue-rotate(10deg) contrast(1.02)", None),
    f("frost", "Escarcha", "Clima", "saturate(0.8) hue-rotate(14deg) brightness(1.12) contrast(0.98)", None),
    // --- Textura (GL) ---
    gl("vignette", "Viñeta", "Textura", "contrast(1.06) brightness(0.96)", "vignette"),
    gl("grain", "Grano", "Textura", "contrast(1.08) saturate(0.96)", "grain"),
    gl("chroma", "Croma", "Textura", "contrast(1.08) saturate(1.12)", "chromatic"),
    gl("vhs", "VHS", "Textura", "saturate(1.18) contrast(1.06) hue-rotate(-4deg)", "vhs"),
    gl("bloom", "Resplandor", "Textura", "brightness(1.1) contrast(0.94) saturate(1.06)", "bloom"),
    gl("rgbSplit", "División RGB", "Textura", "contrast(1.1) saturate(1.15)", "rgb-split"),
    gl("radialBlur", "Desenfoque radial", "Textura", "blur(0.5px) contrast(1.04)", "radial-blur"),
    gl("directionalBlur", "Desenfoque direccional", "Textura", "blur(0.4px)", "directional-blur"),
    gl("posterize", "Posterizar", "Textura", "contrast(1.3) saturate(1.35)", "posterize"),
    // --- Firma (GL portado) ---
    gl("burgundyHaze", "Bruma borgoña", "Firma", "sepia(0.35) hue-rotate(-18deg) saturate(1.3) contrast(1.05)", "bruma-borgona"),
    gl("dreamSunset", "Atardecer de ensueño", "Firma", "sepia(0.3) saturate(1.45) hue-rotate(-14deg) brightness(1.05)", "atardecer-ensueno"),
    gl("mistyGlow", "Brillo brumoso", "Firma", "brightness(1.14) contrast(0.92) saturate(1.1)", "brillo-brumoso"),
    gl("pixelNoir", "Píxel noir", "Firma", "grayscale(1) contrast(1.35) brightness(0.95)", "pixel-noir"),
    gl("retroLove", "Cariño retro", "Firma", "sepia(0.34) saturate(1.1) contrast(1.06) brightness(1.02)", "carino-retro"),
    gl("khakiDream", "Sueño caqui", "Firma", "sepia(0.42) saturate(0.95) brightness(1.06) contrast(0.96)", "sueno-caqui"),
    gl("gingerSoft", "Jengibre suave", "Firma", "sepia(0.3) saturate(1.2) hue-rotate(-8deg) brightness(1.04)", "jengibre-suave"),
    gl("hauntedCanvas", "Lienzo embrujado", "Firma", "saturate(1.25) hue-rotate(255deg) contrast(1.12) brightness(0.96)", "lienzo-embrujado"),
    // --- Populares (looks generales, solo color) ---
    f("hdVivid", "Vívido HD", "Populares", "saturate(1.45) contrast(1.15) brightness(1.03)", None),
    f("bwCinema", "Cine en B/N", "Populares", "grayscale(1) contrast(1.45) brightness(0.92)", None),
    f("dark4k", "4K oscuro", "Populares", "contrast(1.3) brightness(0.85) saturate(1.15)", None),
    f("darkYellow", "Amarillo oscuro", "Populares", "sepia(0.45) saturate(1.5) brightness(0.86) contrast(1.15) hue-rotate(-6deg)", None),
    f("hdClear", "HD nítido", "Populares", "contrast(1.18) saturate(1.12) brightness(1.04)", None),
    f("tealOrange", "Azul y naranja", "Populares", "sepia(0.25) saturate(1.4) hue-rotate(-12deg) contrast(1.12)", None),
    f("moody", "Melancólico", "Populares", "saturate(0.75) contrast(1.12) brightness(0.88)", None),
    f("goldenHour", "Hora dorada", "Populares", "sepia(0.3) saturate(1.35) brightness(1.06) hue-rotate(-10deg)", None),
    f("blockbuster", "Taquillazo", "Populares", "contrast(1.25) saturate(1.2) brightness(0.94)", None),
    f("desertCine", "Cine desértico", "Populares", "sepia(0.5) saturate(1.2) contrast(1.15) brightness(0.95)", None),
    f("digitalGreen", "Verde digital", "Populares", "sepia(0.4) hue-rotate(50deg) saturate(1.3) contrast(1.2) brightness(0.9)", None),
    f("nightCity", "Ciudad nocturna", "Populares", "sepia(0.3) hue-rotate(170deg) saturate(1.4) contrast(1.15) brightness(0.9)", None),
    f("cleanWhite", "Blanco limpio", "Populares", "brightness(1.12) contrast(0.95) saturate(0.9)", None),
    f("airy", "Luminoso", "Populares", "brightness(1.15) contrast(0.92) saturate(1.05)", None),
    f("feedWarm", "Feed cálido", "Populares", "sepia(0.2) saturate(1.25) brightness(1.05) contrast(1.05)", None),
    f("feedCool", "Feed frío", "Populares", "sepia(0.2) hue-rotate(170deg) saturate(1.1) brightness(1.05)", None),
    f("colorPop", "Color pop", "Populares", "saturate(1.8) contrast(1.1)", None),
    f("softFilm", "Película suave", "Populares", "contrast(0.9) saturate(0.85) brightness(1.06) sepia(0.12)", None),
    f("hardContrast", "Contraste duro", "Populares", "contrast(1.6) saturate(1.1)", None),
    f("inkBw", "Tinta B/N", "Populares", "grayscale(1) contrast(1.8) brightness(1.05)", None),
    f("softBw", "B/N suave", "Populares", "grayscale(1) contrast(0.88) brightness(1.08)", None),
    f("brightBw", "B/N luminoso", "Populares", "grayscale(1) brightness(1.2) contrast(1.1)", None),
    f("nightVision", "Visión nocturna", "Populares", "mono(0.3,0.6,0.1) ev(0.35) con(0.35) sh(125,1.2) mi(120,0.9) hi(110,0.5)", None),
    f("thermal", "Térmico", "Populares", "invert(1) hue-rotate(180deg) saturate(2) contrast(1.3)", None),
    f("negative", "Negativo", "Populares", "invert(1)", None),
    f("purpleDusk", "Crepúsculo morado", "Populares", "sepia(0.3) hue-rotate(230deg) saturate(1.3) contrast(1.08)", None),
    f("cherry", "Cereza", "Populares", "sepia(0.25) hue-rotate(-35deg) saturate(1.5) contrast(1.05)", None),
    f("autumn", "Otoño", "Populares", "sepia(0.4) saturate(1.4) hue-rotate(-15deg) contrast(1.06)", None),
    f("spring", "Primavera", "Populares", "sepia(0.15) hue-rotate(40deg) saturate(1.35) brightness(1.06)", None),
    f("tropical", "Tropical", "Populares", "saturate(1.6) hue-rotate(-8deg) brightness(1.05) contrast(1.08)", None),
    f("beach", "Playa", "Populares", "brightness(1.1) saturate(1.3) contrast(1.02) sepia(0.1)", None),
    f("food", "Comida", "Populares", "sepia(0.15) saturate(1.35) brightness(1.06) contrast(1.08)", None),
    f("selfie", "Selfie", "Populares", "brightness(1.08) contrast(0.95) saturate(1.08) sepia(0.08)", None),
    f("glowSkin", "Piel luminosa", "Populares", "brightness(1.12) contrast(0.9) saturate(1.05) sepia(0.1)", None),
    f("y2k", "Y2K", "Populares", "saturate(1.4) contrast(1.1) hue-rotate(-10deg) brightness(1.08)", None),
    f("lomo", "Lomo", "Populares", "contrast(1.35) saturate(1.4) brightness(0.92)", None),
    f("washed", "Lavado", "Populares", "contrast(0.78) saturate(0.7) brightness(1.1)", None),
    f("nineties", "Noventas", "Populares", "sepia(0.25) contrast(0.88) saturate(0.9) brightness(1.06)", None),
    f("greenCine", "Cine verdoso", "Populares", "sepia(0.3) hue-rotate(40deg) saturate(0.9) contrast(1.15) brightness(0.92)", None),
    f("blueHour", "Hora azul", "Populares", "sepia(0.35) hue-rotate(180deg) saturate(1.2) brightness(0.95) contrast(1.05)", None),
    f("sunKissed", "Besado por el sol", "Populares", "sepia(0.22) saturate(1.3) brightness(1.1)", None),
    f("horror", "Terror", "Populares", "grayscale(0.6) sepia(0.2) contrast(1.4) brightness(0.75)", None),
    f("dramatic", "Dramático", "Populares", "contrast(1.45) brightness(0.88) saturate(0.85)", None),
    f("urban", "Urbano", "Populares", "saturate(0.7) contrast(1.25) brightness(0.95)", None),
    f("gamer", "Gamer", "Populares", "saturate(1.7) contrast(1.2) brightness(1.02)", None),
    f("pro", "Profesional", "Populares", "contrast(1.12) saturate(1.08) brightness(1.02)", None),
    f("electricPink", "Rosa eléctrico", "Populares", "sepia(0.3) hue-rotate(-70deg) saturate(1.8) contrast(1.08)", None),
    f("steel", "Acero", "Populares", "grayscale(0.5) sepia(0.2) hue-rotate(180deg) contrast(1.2)", None),
    // --- Película ---
    f("n_pelicula_kodak_suave", "Kodak suave", "Película", "sepia(0.22) saturate(1.1) hue-rotate(-6deg) brightness(1.04) contrast(1.06)", None),
    f("n_pelicula_pelicula_35_mm", "Película 35 mm", "Película", "sepia(0.18) saturate(1.05) hue-rotate(-4deg) contrast(1.12)", None),
    f("n_pelicula_pelicula_dorada", "Película dorada", "Película", "sepia(0.34) saturate(1.18) hue-rotate(-10deg) brightness(1.05) contrast(1.04)", None),
    f("n_pelicula_pelicula_verde", "Película verde", "Película", "sepia(0.25) saturate(0.95) hue-rotate(38deg) brightness(0.97) contrast(1.1)", None),
    f("n_pelicula_pelicula_fria", "Película fría", "Película", "sepia(0.15) saturate(0.95) hue-rotate(175deg) contrast(1.08)", None),
    f("n_pelicula_pelicula_lavada", "Película lavada", "Película", "sepia(0.2) saturate(0.8) hue-rotate(-3deg) brightness(1.08) contrast(0.84)", None),
    f("n_pelicula_pelicula_quemada", "Película quemada", "Película", "sepia(0.3) saturate(1.3) hue-rotate(-14deg) brightness(1.1) contrast(1.15)", None),
    f("n_pelicula_pelicula_nocturna", "Película nocturna", "Película", "sepia(0.2) saturate(1.1) hue-rotate(195deg) brightness(0.86) contrast(1.2)", None),
    f("n_pelicula_pelicula_8_mm", "Película 8 mm", "Película", "sepia(0.4) saturate(0.9) hue-rotate(-8deg) brightness(0.98) contrast(1.05) blur(0.3px)", None),
    f("n_pelicula_cinta_vieja", "Cinta vieja", "Película", "sepia(0.45) saturate(0.75) hue-rotate(-5deg) brightness(0.95) contrast(0.9) blur(0.4px)", None),
    f("n_pelicula_fotograma_rosa", "Fotograma rosa", "Película", "sepia(0.2) saturate(1.2) hue-rotate(-35deg) brightness(1.05)", None),
    f("n_pelicula_pelicula_de_verano", "Película de verano", "Película", "sepia(0.28) saturate(1.3) hue-rotate(-8deg) brightness(1.08) contrast(1.02)", None),
    // --- CCD ---
    f("n_ccd_ccd_clasico", "CCD clásico", "CCD", "sepia(0.12) saturate(1.35) hue-rotate(-6deg) brightness(1.08) contrast(1.18)", None),
    f("n_ccd_ccd_azulado", "CCD azulado", "CCD", "sepia(0.1) saturate(1.25) hue-rotate(185deg) brightness(1.06) contrast(1.15)", None),
    f("n_ccd_ccd_calido", "CCD cálido", "CCD", "sepia(0.25) saturate(1.4) hue-rotate(-10deg) brightness(1.08) contrast(1.12)", None),
    f("n_ccd_ccd_flash", "CCD flash", "CCD", "saturate(1.2) brightness(1.22) contrast(1.25)", None),
    f("n_ccd_ccd_pastel", "CCD pastel", "CCD", "sepia(0.1) saturate(1.1) hue-rotate(-4deg) brightness(1.15) contrast(0.95)", None),
    f("n_ccd_ccd_ciudad", "CCD ciudad", "CCD", "sepia(0.05) saturate(1.3) hue-rotate(190deg) brightness(0.98) contrast(1.3)", None),
    f("n_ccd_ccd_verano", "CCD verano", "CCD", "sepia(0.2) saturate(1.5) hue-rotate(-8deg) brightness(1.1) contrast(1.15)", None),
    f("n_ccd_ccd_2005", "CCD 2005", "CCD", "sepia(0.15) saturate(1.2) hue-rotate(-12deg) brightness(1.05) contrast(1.2) blur(0.2px)", None),
    f("n_ccd_ccd_rosado", "CCD rosado", "CCD", "sepia(0.15) saturate(1.3) hue-rotate(-30deg) brightness(1.1) contrast(1.08)", None),
    f("n_ccd_ccd_tarde", "CCD tarde", "CCD", "sepia(0.3) saturate(1.35) hue-rotate(-14deg) brightness(1.04) contrast(1.1)", None),
    f("n_ccd_ccd_punzante", "CCD punzante", "CCD", "sepia(0.05) saturate(1.6) brightness(1.02) contrast(1.3)", None),
    f("n_ccd_ccd_suave", "CCD suave", "CCD", "sepia(0.1) saturate(1.1) hue-rotate(-3deg) brightness(1.12) contrast(0.92) blur(0.3px)", None),
    // --- Noche ---
    f("n_noche_noche_azul", "Noche azul", "Noche", "sepia(0.2) saturate(1.2) hue-rotate(190deg) brightness(0.8) contrast(1.25)", None),
    f("n_noche_neon_de_calle", "Neón de calle", "Noche", "sepia(0.1) saturate(1.6) hue-rotate(200deg) brightness(0.85) contrast(1.3)", None),
    f("n_noche_luz_de_farola", "Luz de farola", "Noche", "sepia(0.35) saturate(1.3) hue-rotate(-14deg) brightness(0.82) contrast(1.2)", None),
    f("n_noche_medianoche", "Medianoche", "Noche", "sepia(0.15) saturate(1.05) hue-rotate(205deg) brightness(0.72) contrast(1.3)", None),
    f("n_noche_noche_morada", "Noche morada", "Noche", "sepia(0.2) saturate(1.4) hue-rotate(235deg) brightness(0.8) contrast(1.2)", None),
    f("n_noche_ciudad_lluviosa", "Ciudad lluviosa", "Noche", "sepia(0.1) saturate(0.9) hue-rotate(185deg) brightness(0.84) contrast(1.22) blur(0.3px)", None),
    f("n_noche_madrugada", "Madrugada", "Noche", "sepia(0.2) saturate(0.95) hue-rotate(200deg) brightness(0.9) contrast(1.1)", None),
    f("n_noche_sombras_profundas", "Sombras profundas", "Noche", "saturate(1.1) brightness(0.7) contrast(1.5)", None),
    f("n_noche_luna_llena", "Luna llena", "Noche", "grayscale(0.3) sepia(0.05) saturate(0.8) hue-rotate(195deg) brightness(0.88) contrast(1.15)", None),
    f("n_noche_bar_de_noche", "Bar de noche", "Noche", "sepia(0.4) saturate(1.4) hue-rotate(-18deg) brightness(0.78) contrast(1.25)", None),
    f("n_noche_noche_verde", "Noche verde", "Noche", "sepia(0.25) saturate(1.1) hue-rotate(60deg) brightness(0.8) contrast(1.2)", None),
    f("n_noche_taxi_nocturno", "Taxi nocturno", "Noche", "sepia(0.45) saturate(1.3) hue-rotate(-6deg) brightness(0.8) contrast(1.25)", None),
    // --- Playa ---
    f("n_playa_mar_turquesa", "Mar turquesa", "Playa", "saturate(1.5) hue-rotate(165deg) brightness(1.08) contrast(1.05)", None),
    f("n_playa_arena_clara", "Arena clara", "Playa", "sepia(0.18) saturate(1.15) hue-rotate(-4deg) brightness(1.14)", None),
    f("n_playa_verano_brillante", "Verano brillante", "Playa", "sepia(0.12) saturate(1.5) hue-rotate(-6deg) brightness(1.12) contrast(1.08)", None),
    f("n_playa_ola_fresca", "Ola fresca", "Playa", "saturate(1.3) hue-rotate(175deg) brightness(1.08) contrast(1.02)", None),
    f("n_playa_isla", "Isla", "Playa", "sepia(0.1) saturate(1.6) hue-rotate(150deg) brightness(1.1) contrast(1.05)", None),
    f("n_playa_mediodia", "Mediodía", "Playa", "sepia(0.1) saturate(1.25) brightness(1.18) contrast(1.1)", None),
    f("n_playa_piel_bronceada", "Piel bronceada", "Playa", "sepia(0.3) saturate(1.3) hue-rotate(-10deg) brightness(1.06) contrast(1.05)", None),
    f("n_playa_palmeras", "Palmeras", "Playa", "sepia(0.1) saturate(1.5) hue-rotate(45deg) brightness(1.05) contrast(1.1)", None),
    f("n_playa_bahia", "Bahía", "Playa", "saturate(1.35) hue-rotate(180deg) brightness(1.1)", None),
    f("n_playa_chiringuito", "Chiringuito", "Playa", "sepia(0.25) saturate(1.4) hue-rotate(-12deg) brightness(1.08) contrast(1.06)", None),
    f("n_playa_espuma", "Espuma", "Playa", "saturate(0.95) hue-rotate(170deg) brightness(1.18) contrast(0.95)", None),
    f("n_playa_horizonte", "Horizonte", "Playa", "sepia(0.1) saturate(1.3) hue-rotate(185deg) brightness(1.05) contrast(1.12)", None),
    // --- Comida ---
    f("n_comida_plato_caliente", "Plato caliente", "Comida", "sepia(0.3) saturate(1.45) hue-rotate(-10deg) brightness(1.08) contrast(1.1)", None),
    f("n_comida_verde_fresco", "Verde fresco", "Comida", "sepia(0.1) saturate(1.5) hue-rotate(42deg) brightness(1.08) contrast(1.08)", None),
    f("n_comida_postre", "Postre", "Comida", "sepia(0.2) saturate(1.35) hue-rotate(-25deg) brightness(1.12)", None),
    f("n_comida_cafe", "Café", "Comida", "sepia(0.5) saturate(1.1) hue-rotate(-8deg) brightness(0.96) contrast(1.1)", None),
    f("n_comida_pan_recien_hecho", "Pan recién hecho", "Comida", "sepia(0.4) saturate(1.25) hue-rotate(-6deg) brightness(1.08) contrast(1.05)", None),
    f("n_comida_fruta_jugosa", "Fruta jugosa", "Comida", "sepia(0.1) saturate(1.7) hue-rotate(-6deg) brightness(1.06) contrast(1.1)", None),
    f("n_comida_barbacoa", "Barbacoa", "Comida", "sepia(0.38) saturate(1.4) hue-rotate(-14deg) brightness(0.98) contrast(1.2)", None),
    f("n_comida_helado", "Helado", "Comida", "sepia(0.05) saturate(1.2) hue-rotate(-20deg) brightness(1.16) contrast(0.95)", None),
    f("n_comida_ensalada", "Ensalada", "Comida", "sepia(0.05) saturate(1.4) hue-rotate(55deg) brightness(1.1) contrast(1.05)", None),
    f("n_comida_chocolate", "Chocolate", "Comida", "sepia(0.5) saturate(1.2) hue-rotate(-10deg) brightness(0.88) contrast(1.15)", None),
    f("n_comida_marisco", "Marisco", "Comida", "sepia(0.05) saturate(1.3) hue-rotate(170deg) brightness(1.08) contrast(1.08)", None),
    f("n_comida_mesa_rustica", "Mesa rústica", "Comida", "sepia(0.45) saturate(1.1) hue-rotate(-6deg) brightness(0.98) contrast(1.12)", None),
    // --- Mascota ---
    f("n_mascota_pelaje_suave", "Pelaje suave", "Mascota", "sepia(0.2) saturate(1.1) hue-rotate(-4deg) brightness(1.1) contrast(0.95)", None),
    f("n_mascota_ojos_vivos", "Ojos vivos", "Mascota", "sepia(0.05) saturate(1.4) brightness(1.06) contrast(1.18)", None),
    f("n_mascota_gato_dorado", "Gato dorado", "Mascota", "sepia(0.3) saturate(1.25) hue-rotate(-10deg) brightness(1.08) contrast(1.06)", None),
    f("n_mascota_perro_feliz", "Perro feliz", "Mascota", "sepia(0.15) saturate(1.4) hue-rotate(-4deg) brightness(1.1) contrast(1.1)", None),
    f("n_mascota_mascota_pastel", "Mascota pastel", "Mascota", "sepia(0.08) saturate(1.05) hue-rotate(-8deg) brightness(1.16) contrast(0.9)", None),
    f("n_mascota_jardin", "Jardín", "Mascota", "sepia(0.1) saturate(1.45) hue-rotate(48deg) brightness(1.08) contrast(1.08)", None),
    f("n_mascota_cachorro", "Cachorro", "Mascota", "sepia(0.12) saturate(1.2) hue-rotate(-6deg) brightness(1.14) contrast(0.96)", None),
    f("n_mascota_siesta", "Siesta", "Mascota", "sepia(0.3) saturate(0.95) hue-rotate(-5deg) brightness(1.06) contrast(0.9) blur(0.3px)", None),
    f("n_mascota_plumas", "Plumas", "Mascota", "sepia(0.05) saturate(1.5) hue-rotate(170deg) brightness(1.08) contrast(1.1)", None),
    f("n_mascota_peludito", "Peludito", "Mascota", "sepia(0.22) saturate(1.15) hue-rotate(-8deg) brightness(1.12) contrast(0.92)", None),
    f("n_mascota_aventura_canina", "Aventura canina", "Mascota", "sepia(0.18) saturate(1.4) hue-rotate(-6deg) brightness(1.06) contrast(1.18)", None),
    f("n_mascota_acuario", "Acuario", "Mascota", "saturate(1.4) hue-rotate(190deg) brightness(0.96) contrast(1.12)", None),
    // --- Natural ---
    f("n_natural_bosque", "Bosque verde", "Natural", "sepia(0.1) saturate(1.3) hue-rotate(50deg) brightness(0.98) contrast(1.1)", None),
    f("n_natural_montana", "Montaña", "Natural", "saturate(1.1) hue-rotate(180deg) brightness(1.02) contrast(1.2)", None),
    f("n_natural_prado", "Prado", "Natural", "sepia(0.05) saturate(1.5) hue-rotate(42deg) brightness(1.08) contrast(1.05)", None),
    f("n_natural_rocio", "Rocío", "Natural", "sepia(0.05) saturate(1.2) hue-rotate(70deg) brightness(1.12) contrast(0.96)", None),
    f("n_natural_piedra", "Piedra", "Natural", "sepia(0.2) saturate(0.8) hue-rotate(-4deg) contrast(1.2)", None),
    f("n_natural_rio", "Río", "Natural", "saturate(1.3) hue-rotate(175deg) brightness(1.04) contrast(1.1)", None),
    f("n_natural_hojas_secas", "Hojas secas", "Natural", "sepia(0.5) saturate(1.3) hue-rotate(-14deg) contrast(1.12)", None),
    f("n_natural_cielo_abierto", "Cielo abierto", "Natural", "saturate(1.4) hue-rotate(185deg) brightness(1.1) contrast(1.05)", None),
    f("n_natural_musgo", "Musgo", "Natural", "sepia(0.2) saturate(1.1) hue-rotate(72deg) brightness(0.92) contrast(1.15)", None),
    f("n_natural_amanecer_en_el_campo", "Amanecer en el campo", "Natural", "sepia(0.3) saturate(1.3) hue-rotate(-12deg) brightness(1.06) contrast(1.05)", None),
    f("n_natural_nieve", "Nieve fresca", "Natural", "saturate(0.85) hue-rotate(195deg) brightness(1.18)", None),
    f("n_natural_selva", "Selva", "Natural", "sepia(0.1) saturate(1.6) hue-rotate(58deg) brightness(0.94) contrast(1.2)", None),
    // --- Cremoso ---
    f("n_cremoso_crema", "Crema", "Cremoso", "sepia(0.18) saturate(0.92) hue-rotate(-4deg) brightness(1.14) contrast(0.9)", None),
    f("n_cremoso_leche", "Leche", "Cremoso", "sepia(0.1) saturate(0.85) hue-rotate(-3deg) brightness(1.2) contrast(0.88)", None),
    f("n_cremoso_vainilla", "Vainilla", "Cremoso", "sepia(0.25) hue-rotate(-6deg) brightness(1.14) contrast(0.9) blur(0.2px)", None),
    f("n_cremoso_nube_rosa", "Nube rosa", "Cremoso", "sepia(0.1) saturate(1.05) hue-rotate(-28deg) brightness(1.16) contrast(0.88) blur(0.3px)", None),
    f("n_cremoso_melocoton", "Melocotón cremoso", "Cremoso", "sepia(0.2) saturate(1.15) hue-rotate(-18deg) brightness(1.14) contrast(0.92)", None),
    f("n_cremoso_caramelo_suave", "Caramelo suave", "Cremoso", "sepia(0.32) saturate(1.05) hue-rotate(-8deg) brightness(1.1) contrast(0.92)", None),
    f("n_cremoso_algodon", "Algodón", "Cremoso", "sepia(0.05) saturate(0.95) hue-rotate(-10deg) brightness(1.2) contrast(0.86) blur(0.3px)", None),
    f("n_cremoso_lavanda_crema", "Lavanda crema", "Cremoso", "sepia(0.08) saturate(0.95) hue-rotate(255deg) brightness(1.15) contrast(0.9)", None),
    f("n_cremoso_mantequilla", "Mantequilla", "Cremoso", "sepia(0.3) saturate(1.1) hue-rotate(-4deg) brightness(1.16) contrast(0.92)", None),
    f("n_cremoso_porcelana", "Porcelana", "Cremoso", "sepia(0.04) saturate(0.88) brightness(1.18) contrast(0.92)", None),
    f("n_cremoso_perla", "Perla", "Cremoso", "sepia(0.06) saturate(0.9) hue-rotate(185deg) brightness(1.18) contrast(0.9)", None),
    f("n_cremoso_piel_de_seda", "Piel de seda", "Cremoso", "sepia(0.15) hue-rotate(-8deg) brightness(1.15) contrast(0.9) blur(0.2px)", None),
    // --- Digital ---
    f("n_digital_pantalla_lcd", "Pantalla LCD", "Digital", "saturate(1.2) brightness(1.08) contrast(1.22)", None),
    f("n_digital_cibernetico", "Cibernético", "Digital", "sepia(0.1) saturate(1.5) hue-rotate(195deg) brightness(0.95) contrast(1.3)", None),
    f("n_digital_matriz", "Matriz", "Digital", "sepia(0.4) saturate(1.5) hue-rotate(60deg) brightness(0.9) contrast(1.3)", None),
    f("n_digital_holograma", "Holograma", "Digital", "sepia(0.1) saturate(1.4) hue-rotate(215deg) brightness(1.05) contrast(1.2)", None),
    f("n_digital_retro_8_bits", "Retro 8 bits", "Digital", "saturate(1.8) contrast(1.3)", None),
    f("n_digital_vaporwave", "Vaporwave", "Digital", "sepia(0.2) saturate(1.5) hue-rotate(-60deg) brightness(1.05) contrast(1.12)", None),
    f("n_digital_terminal", "Terminal", "Digital", "grayscale(0.2) sepia(0.4) saturate(1.8) hue-rotate(62deg) brightness(0.85) contrast(1.4)", None),
    f("n_digital_sintetico", "Sintético", "Digital", "saturate(1.7) hue-rotate(260deg) contrast(1.2)", None),
    f("n_digital_interfaz_fria", "Interfaz fría", "Digital", "saturate(1.1) hue-rotate(190deg) brightness(1.06) contrast(1.18)", None),
    f("n_digital_realidad_virtual", "Realidad virtual", "Digital", "sepia(0.1) saturate(1.6) hue-rotate(285deg) brightness(0.98) contrast(1.2)", None),
    f("n_digital_pixel_brillante", "Píxel brillante", "Digital", "saturate(1.9) hue-rotate(-6deg) brightness(1.08) contrast(1.25)", None),
    f("n_digital_senal_digital", "Señal digital", "Digital", "sepia(0.05) saturate(1.3) hue-rotate(150deg) brightness(0.98) contrast(1.3)", None),
    // --- Atardecer ---
    f("n_atardecer_sol_naranja", "Sol naranja", "Atardecer", "sepia(0.3) saturate(1.5) hue-rotate(-16deg) brightness(1.04) contrast(1.1)", None),
    f("n_atardecer_cielo_rosa", "Cielo rosa", "Atardecer", "sepia(0.18) saturate(1.4) hue-rotate(-38deg) brightness(1.08) contrast(1.05)", None),
    f("n_atardecer_ultima_luz", "Última luz", "Atardecer", "sepia(0.38) saturate(1.3) hue-rotate(-12deg) brightness(0.92) contrast(1.2)", None),
    f("n_atardecer_horizonte_rojo", "Horizonte rojo", "Atardecer", "sepia(0.3) saturate(1.7) hue-rotate(-26deg) brightness(0.98) contrast(1.15)", None),
    f("n_atardecer_dorado_profundo", "Dorado profundo", "Atardecer", "sepia(0.45) saturate(1.4) hue-rotate(-12deg) brightness(0.96) contrast(1.15)", None),
    f("n_atardecer_crepusculo", "Crepúsculo", "Atardecer", "sepia(0.25) saturate(1.3) hue-rotate(-50deg) brightness(0.94) contrast(1.15)", None),
    f("n_atardecer_brasas", "Brasas", "Atardecer", "sepia(0.4) saturate(1.6) hue-rotate(-20deg) brightness(0.9) contrast(1.25)", None),
    f("n_atardecer_tarde_lila", "Tarde lila", "Atardecer", "sepia(0.15) saturate(1.25) hue-rotate(-70deg) brightness(1.04) contrast(1.08)", None),
    f("n_atardecer_mar_al_ocaso", "Mar al ocaso", "Atardecer", "sepia(0.2) saturate(1.4) hue-rotate(-8deg) contrast(1.12)", None),
    f("n_atardecer_luz_calida", "Luz cálida", "Atardecer", "sepia(0.3) saturate(1.2) hue-rotate(-8deg) brightness(1.1)", None),
    f("n_atardecer_siluetas", "Siluetas", "Atardecer", "sepia(0.25) saturate(1.2) hue-rotate(-14deg) brightness(0.82) contrast(1.45)", None),
    f("n_atardecer_cielo_incendiado", "Cielo incendiado", "Atardecer", "sepia(0.35) saturate(1.8) hue-rotate(-24deg) contrast(1.2)", None),
    // --- Acción ---
    f("n_accion_impacto", "Impacto", "Acción", "saturate(1.3) brightness(0.98) contrast(1.5)", None),
    f("n_accion_explosion", "Explosión", "Acción", "sepia(0.3) saturate(1.6) hue-rotate(-14deg) contrast(1.4)", None),
    f("n_accion_persecucion", "Persecución", "Acción", "sepia(0.1) saturate(1.1) hue-rotate(185deg) brightness(0.92) contrast(1.35)", None),
    f("n_accion_acero_frio", "Acero frío", "Acción", "grayscale(0.2) saturate(0.8) hue-rotate(190deg) brightness(0.96) contrast(1.35)", None),
    f("n_accion_cine_belico", "Cine bélico", "Acción", "grayscale(0.1) sepia(0.25) saturate(0.7) hue-rotate(12deg) brightness(0.9) contrast(1.4)", None),
    f("n_accion_velocidad", "Velocidad", "Acción", "saturate(1.4) brightness(1.02) contrast(1.3)", None),
    f("n_accion_heroico", "Heroico", "Acción", "sepia(0.2) saturate(1.4) hue-rotate(-8deg) contrast(1.3)", None),
    f("n_accion_metal_oxidado", "Metal oxidado", "Acción", "sepia(0.4) saturate(0.9) hue-rotate(-10deg) brightness(0.92) contrast(1.3)", None),
    f("n_accion_combate", "Combate", "Acción", "grayscale(0.15) sepia(0.15) hue-rotate(10deg) brightness(0.88) contrast(1.45)", None),
    f("n_accion_polvo_del_desierto", "Polvo del desierto", "Acción", "sepia(0.5) saturate(1.1) hue-rotate(-8deg) contrast(1.25)", None),
    f("n_accion_trailer", "Tráiler de acción", "Acción", "sepia(0.1) saturate(1.2) hue-rotate(175deg) brightness(0.9) contrast(1.4)", None),
    f("n_accion_adrenalina", "Adrenalina", "Acción", "sepia(0.05) saturate(1.7) hue-rotate(-6deg) contrast(1.35)", None),
    // --- Flash ---
    f("n_flash_flash_directo", "Flash directo", "Flash", "saturate(1.1) brightness(1.3) contrast(1.2)", None),
    f("n_flash_flash_de_fiesta", "Flash de fiesta", "Flash", "sepia(0.05) saturate(1.4) hue-rotate(-10deg) brightness(1.25) contrast(1.3)", None),
    f("n_flash_flash_blanco", "Flash blanco", "Flash", "saturate(0.9) brightness(1.4) contrast(1.1)", None),
    f("n_flash_flash_calido", "Flash cálido", "Flash", "sepia(0.2) saturate(1.3) hue-rotate(-8deg) brightness(1.3) contrast(1.15)", None),
    f("n_flash_flash_frio", "Flash frío", "Flash", "saturate(1.1) hue-rotate(185deg) brightness(1.28) contrast(1.2)", None),
    f("n_flash_flash_rosa", "Flash rosa", "Flash", "sepia(0.1) saturate(1.3) hue-rotate(-30deg) brightness(1.3) contrast(1.1)", None),
    f("n_flash_sobreexpuesto", "Sobreexpuesto", "Flash", "sepia(0.1) saturate(0.9) brightness(1.45) contrast(0.95)", None),
    f("n_flash_paparazzi", "Paparazzi", "Flash", "grayscale(0.2) brightness(1.35) contrast(1.35)", None),
    f("n_flash_flash_nocturno", "Flash nocturno", "Flash", "sepia(0.05) saturate(1.3) hue-rotate(200deg) brightness(1.2) contrast(1.4)", None),
    f("n_flash_disco", "Disco", "Flash", "saturate(1.6) hue-rotate(280deg) brightness(1.2) contrast(1.3)", None),
    f("n_flash_flash_suave", "Flash suave", "Flash", "sepia(0.1) saturate(1.05) hue-rotate(-4deg) brightness(1.22) blur(0.2px)", None),
    f("n_flash_resplandor", "Resplandor de flash", "Flash", "sepia(0.12) saturate(1.2) hue-rotate(-6deg) brightness(1.35) contrast(0.9) blur(0.4px)", None),
    // --- Navidad ---
    f("n_navidad_rojo_navideno", "Rojo navideño", "Navidad", "sepia(0.1) saturate(1.5) hue-rotate(-18deg) brightness(1.02) contrast(1.12)", None),
    f("n_navidad_verde_pino", "Verde pino", "Navidad", "sepia(0.1) saturate(1.3) hue-rotate(55deg) brightness(0.96) contrast(1.15)", None),
    f("n_navidad_nieve_y_luces", "Nieve y luces", "Navidad", "sepia(0.05) saturate(1.15) hue-rotate(190deg) brightness(1.14) contrast(1.05)", None),
    f("n_navidad_chimenea", "Chimenea", "Navidad", "sepia(0.45) saturate(1.4) hue-rotate(-14deg) brightness(0.92) contrast(1.15)", None),
    f("n_navidad_estrella_dorada", "Estrella dorada", "Navidad", "sepia(0.35) saturate(1.4) hue-rotate(-10deg) brightness(1.06) contrast(1.1)", None),
    f("n_navidad_escarcha", "Escarcha navideña", "Navidad", "saturate(0.9) hue-rotate(200deg) brightness(1.14) contrast(1.05) blur(0.2px)", None),
    f("n_navidad_regalo", "Regalo", "Navidad", "sepia(0.1) saturate(1.6) hue-rotate(-8deg) brightness(1.04) contrast(1.1)", None),
    f("n_navidad_bola_brillante", "Bola brillante", "Navidad", "sepia(0.1) saturate(1.5) hue-rotate(-24deg) brightness(1.08) contrast(1.1)", None),
    f("n_navidad_noche_de_invierno", "Noche de invierno", "Navidad", "sepia(0.15) saturate(1.1) hue-rotate(205deg) brightness(0.86) contrast(1.2)", None),
    f("n_navidad_muerdago", "Muérdago", "Navidad", "sepia(0.15) saturate(1.35) hue-rotate(60deg) contrast(1.1)", None),
    f("n_navidad_trineo", "Trineo", "Navidad", "sepia(0.1) saturate(1.2) hue-rotate(190deg) brightness(1.08) contrast(1.1)", None),
    f("n_navidad_mesa_de_cena", "Mesa de cena", "Navidad", "sepia(0.4) saturate(1.3) hue-rotate(-10deg) brightness(0.98) contrast(1.1)", None),
    // --- Año nuevo ---
    f("n_ano_nuevo_cuenta_atras", "Cuenta atrás", "Año nuevo", "sepia(0.05) saturate(1.4) hue-rotate(-6deg) brightness(0.96) contrast(1.3)", None),
    f("n_ano_nuevo_fuegos_dorados", "Fuegos dorados", "Año nuevo", "sepia(0.4) saturate(1.5) hue-rotate(-10deg) brightness(0.9) contrast(1.3)", None),
    f("n_ano_nuevo_confeti", "Confeti", "Año nuevo", "saturate(1.8) hue-rotate(-12deg) brightness(1.08) contrast(1.15)", None),
    f("n_ano_nuevo_champan", "Champán", "Año nuevo", "sepia(0.3) saturate(1.2) hue-rotate(-6deg) brightness(1.1)", None),
    f("n_ano_nuevo_brindis", "Brindis", "Año nuevo", "sepia(0.25) saturate(1.3) hue-rotate(-8deg) brightness(1.06) contrast(1.1)", None),
    f("n_ano_nuevo_medianoche_dorada", "Medianoche dorada", "Año nuevo", "sepia(0.35) saturate(1.4) hue-rotate(-12deg) brightness(0.86) contrast(1.25)", None),
    f("n_ano_nuevo_lentejuelas", "Lentejuelas", "Año nuevo", "sepia(0.1) saturate(1.6) hue-rotate(-20deg) brightness(1.1) contrast(1.2)", None),
    f("n_ano_nuevo_gala", "Gala", "Año nuevo", "sepia(0.15) saturate(1.1) brightness(0.92) contrast(1.3)", None),
    f("n_ano_nuevo_serpentina", "Serpentina", "Año nuevo", "saturate(1.7) hue-rotate(-30deg) brightness(1.06) contrast(1.15)", None),
    f("n_ano_nuevo_estreno_de_ano", "Estreno de año", "Año nuevo", "sepia(0.2) saturate(1.4) hue-rotate(-14deg) brightness(1.08) contrast(1.15)", None),
    f("n_ano_nuevo_plata_y_oro", "Plata y oro", "Año nuevo", "grayscale(0.1) sepia(0.2) saturate(0.9) hue-rotate(-6deg) brightness(1.08) contrast(1.2)", None),
    f("n_ano_nuevo_ano_nuevo_rosa", "Año nuevo rosa", "Año nuevo", "sepia(0.1) saturate(1.4) hue-rotate(-35deg) brightness(1.08) contrast(1.1)", None),
    // --- Y2K ---
    f("n_y2k_y2k_plateado", "Y2K plateado", "Y2K", "grayscale(0.3) saturate(0.9) hue-rotate(190deg) brightness(1.12) contrast(1.2)", None),
    f("n_y2k_y2k_rosa_chicle", "Y2K rosa chicle", "Y2K", "sepia(0.1) saturate(1.6) hue-rotate(-40deg) brightness(1.12) contrast(1.05)", None),
    f("n_y2k_y2k_cibernetico", "Y2K cibernético", "Y2K", "sepia(0.05) saturate(1.5) hue-rotate(200deg) brightness(1.05) contrast(1.25)", None),
    f("n_y2k_camara_digital_2000", "Cámara digital 2000", "Y2K", "sepia(0.1) saturate(1.3) hue-rotate(-6deg) brightness(1.1) contrast(1.2)", None),
    f("n_y2k_mtv", "MTV", "Y2K", "sepia(0.05) saturate(1.9) hue-rotate(-6deg) brightness(1.02) contrast(1.25)", None),
    f("n_y2k_frutiger", "Frutiger", "Y2K", "saturate(1.4) hue-rotate(165deg) brightness(1.12) contrast(1.05)", None),
    f("n_y2k_burbuja", "Burbuja", "Y2K", "saturate(1.3) hue-rotate(230deg) brightness(1.14) blur(0.3px)", None),
    f("n_y2k_metal_liquido", "Metal líquido", "Y2K", "grayscale(0.4) saturate(0.8) hue-rotate(195deg) brightness(1.1) contrast(1.3)", None),
    f("n_y2k_reproductor_mp3", "Reproductor MP3", "Y2K", "saturate(1.2) hue-rotate(210deg) contrast(1.25)", None),
    f("n_y2k_movil_plegable", "Móvil plegable", "Y2K", "sepia(0.05) saturate(1.5) hue-rotate(-20deg) brightness(1.08) contrast(1.15)", None),
    f("n_y2k_chat_de_2003", "Chat de 2003", "Y2K", "saturate(1.4) hue-rotate(175deg) brightness(1.06) contrast(1.18)", None),
    f("n_y2k_disco_compacto", "Disco compacto", "Y2K", "saturate(1.5) hue-rotate(300deg) brightness(1.1) contrast(1.2)", None),
    // --- Cine pro (etalonados) ---
    f("g_cine_pro_turquesa_y_naranja", "Turquesa y naranja", "Cine pro", "teal(1) con(0.35) vib(0.15)", None),
    f("g_cine_pro_superproduccion", "Superproducción", "Cine pro", "teal(0.7) con(0.55) ev(-0.15) sh(205,0.5)", None),
    f("g_cine_pro_drama_de_prestigio", "Drama de prestigio", "Cine pro", "sat(0.72) con(0.4) temp(0.18) sh(160,0.2) ev(-0.2) fade(0.02)", None),
    f("g_cine_pro_thriller_nordico", "Thriller nórdico", "Cine pro", "sat(0.55) con(0.35) temp(-0.35) sh(212,0.45) ev(-0.25)", None),
    f("g_cine_pro_neo_noir", "Neo-noir", "Cine pro", "con(0.6) sh(228,0.6) hi(340,0.22) ev(-0.35) vib(0.2)", None),
    f("g_cine_pro_ciencia_ficcion", "Ciencia ficción", "Cine pro", "temp(-0.3) sh(195,0.7) hi(180,0.2) con(0.4) g(45,-0.5)", None),
    f("g_cine_pro_western", "Western", "Cine pro", "temp(0.5) con(0.35) sh(22,0.35) hi(45,0.35) b(-20,-0.45) g(-35,-0.2)", None),
    f("g_cine_pro_cine_de_epoca", "Cine de época", "Cine pro", "temp(0.28) sat(0.75) fade(0.05) clip(0.03) sh(35,0.2) hi(50,0.25)", None),
    f("g_cine_pro_cine_frances", "Cine francés", "Cine pro", "sat(0.82) sh(150,0.25) hi(48,0.3) con(0.15) fade(0.03) r(-6,0.2)", None),
    f("g_cine_pro_cine_coreano", "Cine coreano", "Cine pro", "sat(0.8) sh(178,0.35) hi(40,0.14) con(0.28) ev(0.08) g(25,-0.3)", None),
    f("g_cine_pro_hong_kong_90", "Hong Kong 90", "Cine pro", "sh(155,0.6) hi(8,0.32) con(0.4) vib(0.35) ev(-0.12)", None),
    f("g_cine_pro_western_crepuscular", "Wéstern crepuscular", "Cine pro", "temp(0.35) sh(265,0.4) hi(30,0.5) con(0.3) ev(-0.15)", None),
    f("g_cine_pro_distopia", "Distopía", "Cine pro", "bleach(0.6) sh(90,0.3) temp(0.1) con(0.2) sat(0.75)", None),
    f("g_cine_pro_plata_retenida", "Plata retenida", "Cine pro", "bleach(0.95) con(0.15) sat(0.7)", None),
    f("g_cine_pro_dia_por_noche", "Día por noche", "Cine pro", "ev(-1.1) temp(-0.75) sat(0.6) sh(222,0.6) con(0.2)", None),
    f("g_cine_pro_fantasia_epica", "Fantasía épica", "Cine pro", "sh(200,0.35) hi(44,0.45) vib(0.35) con(0.3) g(12,0.15)", None),
    f("g_cine_pro_ensayo_indie", "Ensayo indie", "Cine pro", "fade(0.09) clip(0.04) con(-0.15) sat(0.85) sh(200,0.2) hi(38,0.25)", None),
    f("g_cine_pro_romance_de_cine", "Romance de cine", "Cine pro", "temp(0.2) hi(345,0.3) sh(285,0.16) con(0.1) ev(0.12) fade(0.03)", None),
    f("g_cine_pro_cinta_policiaca", "Cinta policíaca", "Cine pro", "sat(0.5) con(0.5) sh(190,0.3) mi(50,0.1) ev(-0.22)", None),
    f("g_cine_pro_sala_imax", "Sala IMAX", "Cine pro", "con(0.45) vib(0.4) sh(215,0.2) c(0,0.2) b(-6,0.2,-0.1)", None),
    // --- Retro (etalonados) ---
    f("g_retro_anos_cincuenta", "Años cincuenta", "Retro", "temp(0.2) vib(0.25) r(6,0.3) g(22,-0.1) c(-6,0.25) fade(0.05) hi(52,0.28)", None),
    f("g_retro_anos_sesenta", "Años sesenta", "Retro", "fade(0.07) sh(250,0.22) hi(48,0.4) sat(0.9) con(0.1) b(-18,0)", None),
    f("g_retro_anos_setenta", "Años setenta", "Retro", "temp(0.5) fade(0.08) sh(18,0.4) hi(45,0.42) g(-30,-0.2) b(-25,-0.4)", None),
    f("g_retro_anos_ochenta", "Años ochenta", "Retro", "vib(0.5) sh(285,0.42) hi(335,0.18) con(0.3) b(10,0.2)", None),
    f("g_retro_anos_noventa", "Años noventa", "Retro", "sh(170,0.3) hi(45,0.22) con(0.25) fade(0.04) sat(0.92)", None),
    f("g_retro_diapositiva_antigua", "Diapositiva antigua", "Retro", "con(0.5) vib(0.4) temp(0.15) sh(350,0.2) r(0,0.25)", None),
    f("g_retro_postal_descolorida", "Postal descolorida", "Retro", "fade(0.14) clip(0.05) sat(0.68) temp(0.25) sh(320,0.18) hi(55,0.25)", None),
    f("g_retro_album_familiar", "Álbum familiar", "Retro", "temp(0.35) fade(0.1) clip(0.06) sat(0.75) con(-0.1) mi(30,0.2)", None),
    f("g_retro_instantanea", "Instantánea", "Retro", "fade(0.08) ev(0.15) sh(205,0.28) hi(42,0.28) con(0.15) sat(0.88)", None),
    f("g_retro_proceso_cruzado", "Proceso cruzado", "Retro", "con(0.5) sh(235,0.5) hi(65,0.5) g(-10,0.3) vib(0.3)", None),
    f("g_retro_carrete_caducado", "Carrete caducado", "Retro", "fade(0.12) sh(310,0.35) hi(95,0.22) sat(0.78) con(-0.05)", None),
    f("g_retro_redscale", "Redscale", "Retro", "mi(16,0.9) sh(5,0.6) hi(38,0.8) sat(0.35) con(0.25)", None),
    f("g_retro_cian_desvaido", "Cian desvaído", "Retro", "fade(0.1) sh(185,0.55) hi(25,0.15) sat(0.8)", None),
    f("g_retro_papel_fotografico", "Papel fotográfico", "Retro", "fade(0.05) clip(0.07) con(0.15) temp(0.15) sat(0.85) hi(50,0.2)", None),
    f("g_retro_tele_de_tubo", "Tele de tubo", "Retro", "sh(220,0.35) vib(0.35) con(0.2) ev(0.08) fade(0.05) hi(190,0.15)", None),
    f("g_retro_cinta_domestica", "Cinta doméstica", "Retro", "fade(0.08) sat(0.82) tint(0.2) sh(230,0.2) con(-0.08) ev(0.06)", None),
    // --- Vlog (etalonados) ---
    f("g_vlog_dia_luminoso", "Día luminoso", "Vlog", "ev(0.32) con(0.1) vib(0.25) temp(0.05)", None),
    f("g_vlog_aire_limpio", "Aire limpio", "Vlog", "ev(0.25) temp(-0.1) sat(0.92) hi(200,0.12) fade(0.02)", None),
    f("g_vlog_cafe_de_domingo", "Café de domingo", "Vlog", "temp(0.28) ev(0.12) sat(0.85) fade(0.05) sh(28,0.22)", None),
    f("g_vlog_rutina_de_manana", "Rutina de mañana", "Vlog", "ev(0.28) temp(0.15) hi(48,0.2) fade(0.04) con(-0.08)", None),
    f("g_vlog_habitacion_acogedora", "Habitación acogedora", "Vlog", "temp(0.38) con(0.12) sh(20,0.25) ev(0.05) b(0,-0.35)", None),
    f("g_vlog_tono_neutro", "Tono neutro", "Vlog", "sat(0.78) con(0.15) fade(0.03) temp(0.05)", None),
    f("g_vlog_piel_perfecta", "Piel perfecta", "Vlog", "ev(0.18) o(0,-0.08,0.18) r(8,-0.12) vib(0.12) hi(25,0.1)", None),
    f("g_vlog_camara_de_movil", "Cámara de móvil", "Vlog", "vib(0.4) con(0.22) ev(0.12) b(0,0.12) g(0,0.1)", None),
    f("g_vlog_viernes_noche", "Viernes noche", "Vlog", "temp(-0.08) sh(260,0.35) hi(25,0.2) con(0.28) vib(0.25)", None),
    f("g_vlog_chica_limpia", "Chica limpia", "Vlog", "ev(0.22) temp(0.1) sat(0.8) hi(30,0.16) o(0,0.05,0.1) g(0,-0.4) b(0,-0.35)", None),
    f("g_vlog_minimo", "Mínimo", "Vlog", "sat(0.6) ev(0.2) con(0.05) fade(0.05)", None),
    f("g_vlog_estudio_blanco", "Estudio blanco", "Vlog", "ev(0.4) con(0.18) sat(0.9) temp(-0.05)", None),
    // --- Viaje (etalonados) ---
    f("g_viaje_santorini", "Santorini", "Viaje", "ev(0.15) b(-8,0.4,-0.05) c(6,0.3) temp(-0.05) hi(45,0.18) con(0.2)", None),
    f("g_viaje_toscana", "Toscana", "Viaje", "temp(0.4) g(-28,0.1) y(-6,0.25) hi(42,0.35) con(0.2) sh(25,0.15)", None),
    f("g_viaje_tokio_de_noche", "Tokio de noche", "Viaje", "sh(245,0.5) hi(320,0.28) c(0,0.35) con(0.35) vib(0.35)", None),
    f("g_viaje_islandia", "Islandia", "Viaje", "temp(-0.35) sat(0.68) con(0.3) sh(205,0.35) g(-12,-0.3)", None),
    f("g_viaje_marrakech", "Marrakech", "Viaje", "temp(0.45) r(8,0.35) o(0,0.35) b(-14,0.25) con(0.28) sh(15,0.2)", None),
    f("g_viaje_bali", "Bali", "Viaje", "g(14,0.4,-0.05) vib(0.3) temp(0.14) hi(50,0.2) con(0.2)", None),
    f("g_viaje_paris", "París", "Viaje", "sat(0.78) sh(225,0.2) hi(38,0.25) fade(0.04) con(0.12)", None),
    f("g_viaje_cuba", "Cuba", "Viaje", "temp(0.32) c(-8,0.5) b(-18,0.3) y(0,0.3) r(4,0.25) con(0.3)", None),
    f("g_viaje_alpes", "Alpes", "Viaje", "temp(-0.18) con(0.3) b(0,0.25,-0.12) g(8,0.1) ev(0.08)", None),
    f("g_viaje_safari", "Safari", "Viaje", "temp(0.48) g(-38,-0.15) y(-8,0.2) con(0.3) b(0,-0.4) sh(30,0.2)", None),
    f("g_viaje_costa_azul", "Costa azul", "Viaje", "c(8,0.4) b(-12,0.35) ev(0.15) hi(40,0.16) vib(0.2)", None),
    f("g_viaje_ruta_66", "Ruta 66", "Viaje", "temp(0.35) sh(190,0.35) hi(35,0.35) con(0.3) fade(0.03) sat(0.9)", None),
    f("g_viaje_nueva_york", "Nueva York", "Viaje", "sat(0.65) con(0.5) sh(210,0.28) temp(-0.06) y(0,0.5)", None),
    f("g_viaje_patagonia", "Patagonia", "Viaje", "temp(-0.22) sh(220,0.3) hi(28,0.32) con(0.35) vib(0.2)", None),
    // --- Urbano (etalonados) ---
    f("g_urbano_asfalto", "Asfalto", "Urbano", "sat(0.5) con(0.48) sh(212,0.2) ev(-0.1)", None),
    f("g_urbano_hormigon", "Hormigón", "Urbano", "sat(0.35) con(0.2) fade(0.06) temp(-0.08)", None),
    f("g_urbano_neon_liquido", "Neón líquido", "Urbano", "sh(250,0.75) hi(315,0.3) vib(0.6) con(0.38) c(0,0.3)", None),
    f("g_urbano_metro", "Metro", "Urbano", "sh(140,0.45) hi(60,0.22) sat(0.78) con(0.3)", None),
    f("g_urbano_azotea", "Azotea", "Urbano", "sh(230,0.35) hi(28,0.4) con(0.28) vib(0.15)", None),
    f("g_urbano_lluvia_de_neon", "Lluvia de neón", "Urbano", "temp(-0.35) sh(200,0.5) m(0,0.6) con(0.4) vib(0.35) ev(-0.1)", None),
    f("g_urbano_grafiti", "Grafiti", "Urbano", "vib(0.75) con(0.42) sat(1.1)", None),
    f("g_urbano_hora_punta", "Hora punta", "Urbano", "temp(0.3) sh(200,0.4) hi(35,0.35) con(0.4)", None),
    f("g_urbano_barrio_viejo", "Barrio viejo", "Urbano", "temp(0.2) sat(0.72) fade(0.05) sh(30,0.22) con(0.25)", None),
    f("g_urbano_aparcamiento", "Aparcamiento", "Urbano", "sh(165,0.5) sat(0.55) con(0.35) ev(-0.2) hi(75,0.16)", None),
    f("g_urbano_ciberciudad", "Ciberciudad", "Urbano", "sh(262,0.8) hi(188,0.35) m(0,0.4) c(0,0.4) con(0.42) vib(0.3)", None),
    f("g_urbano_farolas_naranjas", "Farolas naranjas", "Urbano", "temp(0.55) sh(230,0.35) con(0.3) ev(-0.1) b(0,-0.2)", None),
    // --- Boda (etalonados) ---
    f("g_boda_velo", "Velo", "Boda", "ev(0.3) fade(0.05) sat(0.82) hi(38,0.18) con(-0.1)", None),
    f("g_boda_alianza", "Alianza", "Boda", "temp(0.18) hi(45,0.3) con(0.15) sat(0.9)", None),
    f("g_boda_jardin_ingles", "Jardín inglés", "Boda", "ev(0.18) g(-14,-0.35,0.12) hi(345,0.14) fade(0.05) temp(0.08)", None),
    f("g_boda_champan_rosado", "Champán rosado", "Boda", "hi(15,0.35) mi(350,0.12) ev(0.18) sat(0.85) fade(0.04)", None),
    f("g_boda_primer_baile", "Primer baile", "Boda", "temp(0.35) sh(275,0.25) con(0.22) hi(38,0.3) ev(-0.05)", None),
    f("g_boda_ramo", "Ramo", "Boda", "ev(0.15) m(0,0.2) r(-8,0.1,0.1) g(-8,-0.3) fade(0.04)", None),
    f("g_boda_clasico_eterno", "Clásico eterno", "Boda", "sat(0.7) con(0.25) temp(0.12) fade(0.02)", None),
    f("g_boda_luz_de_iglesia", "Luz de iglesia", "Boda", "temp(0.28) con(0.2) hi(48,0.4) sh(220,0.18) ev(0.05)", None),
    f("g_boda_encaje", "Encaje", "Boda", "ev(0.35) sat(0.65) fade(0.06) temp(0.08) con(-0.05)", None),
    f("g_boda_brisa_de_verano", "Brisa de verano", "Boda", "ev(0.22) temp(0.12) c(0,0.1) g(-10,-0.2) hi(50,0.2)", None),
    // --- Otoño (etalonados) ---
    f("g_otono_hojas_de_arce", "Hojas de arce", "Otoño", "g(-62,0.2) y(-18,0.4) r(4,0.2) temp(0.28) con(0.22)", None),
    f("g_otono_bosque_dorado", "Bosque dorado", "Otoño", "g(-48,0.15) y(-8,0.3) temp(0.35) hi(44,0.3) con(0.2)", None),
    f("g_otono_calabaza", "Calabaza", "Otoño", "temp(0.5) o(-4,0.5) g(-45,-0.1) sh(15,0.3) con(0.25)", None),
    f("g_otono_niebla_de_octubre", "Niebla de octubre", "Otoño", "fade(0.1) sat(0.62) temp(0.12) con(-0.2) g(-30,-0.2)", None),
    f("g_otono_te_chai", "Té chai", "Otoño", "temp(0.4) mi(28,0.28) sat(0.75) fade(0.05) con(0.1)", None),
    f("g_otono_cuero", "Cuero", "Otoño", "temp(0.36) sh(18,0.45) sat(0.75) con(0.4) ev(-0.15)", None),
    f("g_otono_ultima_cosecha", "Última cosecha", "Otoño", "y(-10,0.4) g(-32,0) hi(40,0.35) sh(340,0.18) con(0.25) temp(0.2)", None),
    f("g_otono_chimenea_encendida", "Chimenea encendida", "Otoño", "temp(0.62) con(0.35) ev(-0.15) sh(10,0.35) hi(40,0.2)", None),
    f("g_otono_lluvia_de_otono", "Lluvia de otoño", "Otoño", "temp(-0.14) g(-40,-0.2) sat(0.75) sh(205,0.28) con(0.2)", None),
    f("g_otono_vino_tinto", "Vino tinto", "Otoño", "sh(345,0.5) temp(0.2) g(-40,-0.35) con(0.35) ev(-0.1)", None),
    // --- Invierno (etalonados) ---
    f("g_invierno_nieve_polvo", "Nieve polvo", "Invierno", "ev(0.35) temp(-0.22) sat(0.72) hi(205,0.18) con(0.08)", None),
    f("g_invierno_glaciar", "Glaciar", "Invierno", "temp(-0.5) c(0,0.25) sh(205,0.4) con(0.28) ev(0.1)", None),
    f("g_invierno_aurora_boreal", "Aurora boreal", "Invierno", "sh(165,0.6) hi(290,0.22) vib(0.35) con(0.3) ev(-0.15)", None),
    f("g_invierno_cabana", "Cabaña", "Invierno", "temp(0.42) sh(222,0.35) hi(38,0.35) con(0.25)", None),
    f("g_invierno_cielo_plomizo", "Cielo plomizo", "Invierno", "sat(0.45) temp(-0.14) con(0.12) fade(0.06) ev(-0.06)", None),
    f("g_invierno_cristales_de_hielo", "Cristales de hielo", "Invierno", "temp(-0.38) con(0.4) ev(0.22) sat(0.8) hi(195,0.2)", None),
    f("g_invierno_tarde_de_enero", "Tarde de enero", "Invierno", "temp(-0.15) hi(22,0.35) sh(235,0.35) fade(0.04) ev(0.08)", None),
    f("g_invierno_bufanda_roja", "Bufanda roja", "Invierno", "sat(0.55) r(0,1.1) m(0,0.4) temp(-0.1) con(0.2)", None),
    f("g_invierno_hielo_azul", "Hielo azul", "Invierno", "mi(212,0.3) sh(220,0.55) hi(195,0.15) sat(0.7) con(0.3)", None),
    f("g_invierno_luz_polar", "Luz polar", "Invierno", "temp(-0.3) sh(250,0.35) hi(335,0.2) ev(0.15) sat(0.85)", None),
    // --- Moda (etalonados) ---
    f("g_moda_editorial", "Editorial", "Moda", "con(0.42) sat(0.75) sh(220,0.18) ev(0.08) o(0,-0.05,0.1)", None),
    f("g_moda_pasarela", "Pasarela", "Moda", "con(0.5) ev(0.15) sat(0.85) hi(205,0.1)", None),
    f("g_moda_revista", "Revista", "Moda", "con(0.3) vib(0.3) ev(0.12) r(0,0.25) hi(35,0.12)", None),
    f("g_moda_piel_de_bronce", "Piel de bronce", "Moda", "temp(0.28) o(-5,0.3,-0.1) con(0.35) sh(22,0.28)", None),
    f("g_moda_alta_costura", "Alta costura", "Moda", "bleach(0.45) con(0.1) temp(-0.08) sat(0.85) sh(255,0.14)", None),
    f("g_moda_lookbook", "Lookbook", "Moda", "fade(0.06) sat(0.75) con(0.15) hi(45,0.16) sh(195,0.16)", None),
    f("g_moda_terciopelo", "Terciopelo", "Moda", "sh(320,0.45) con(0.4) ev(-0.15) hi(20,0.15) vib(0.15)", None),
    f("g_moda_cromo", "Cromo", "Moda", "sat(0.35) con(0.5) sh(215,0.25) hi(205,0.14) ev(0.1)", None),
    f("g_moda_denim", "Denim", "Moda", "temp(-0.15) b(-6,0.35) sh(218,0.32) hi(38,0.18) sat(0.85) con(0.2)", None),
    f("g_moda_perfume", "Perfume", "Moda", "hi(28,0.35) ev(0.2) sat(0.78) sh(300,0.16) con(0.08) fade(0.03)", None),
    f("g_moda_lujo_negro", "Lujo negro", "Moda", "con(0.6) ev(-0.3) sat(0.65) hi(42,0.28) sh(230,0.12)", None),
    f("g_moda_cabina_de_fotos", "Cabina de fotos", "Moda", "con(0.45) ev(0.3) vib(0.2) sh(230,0.2) fade(0.02)", None),
    // --- Anime (etalonados) ---
    f("g_anime_cielo_de_verano", "Cielo de verano", "Anime", "b(-10,0.65,0.05) c(0,0.5) g(6,0.45) ev(0.22) vib(0.35)", None),
    f("g_anime_acuarela", "Acuarela", "Anime", "ev(0.28) con(-0.2) fade(0.06) vib(0.3) hi(45,0.16)", None),
    f("g_anime_tarde_melancolica", "Tarde melancólica", "Anime", "sh(280,0.4) hi(25,0.5) vib(0.35) ev(0.06)", None),
    f("g_anime_cerezos", "Cerezos", "Anime", "g(-5,-0.35) hi(340,0.42) mi(335,0.14) ev(0.25) m(0,0.4)", None),
    f("g_anime_estudio_pastoral", "Estudio pastoral", "Anime", "g(10,0.4) y(0,0.25) temp(0.12) hi(50,0.25) ev(0.12) c(0,0.2)", None),
    f("g_anime_noche_estrellada", "Noche estrellada", "Anime", "temp(-0.45) sh(238,0.8) hi(285,0.2) vib(0.45) ev(-0.15) con(0.2)", None),
    f("g_anime_tinta_y_color", "Tinta y color", "Anime", "con(0.75) vib(0.6) fade(0) sat(1.05)", None),
    f("g_anime_neotokio", "Neotokio", "Anime", "sh(270,0.7) hi(172,0.3) r(-12,0.5) con(0.42) vib(0.35)", None),
    f("g_anime_magia_rosa", "Magia rosa", "Anime", "sh(285,0.4) hi(325,0.45) ev(0.15) vib(0.25) b(25,0.1)", None),
    f("g_anime_batalla_final", "Batalla final", "Anime", "con(0.6) temp(0.25) r(0,0.5) o(-6,0.4) sh(235,0.45) ev(-0.1)", None),
    // --- Blanco y negro (etalonados) ---
    f("g_blanco_y_negro_filtro_rojo", "Filtro rojo", "Blanco y negro", "mono(0.85,0.15,0.0) con(0.45)", None),
    f("g_blanco_y_negro_filtro_verde", "Filtro verde", "Blanco y negro", "mono(0.1,0.85,0.05) con(0.2)", None),
    f("g_blanco_y_negro_filtro_azul", "Filtro azul", "Blanco y negro", "mono(0.05,0.2,0.75) con(0.2) ev(0.2)", None),
    f("g_blanco_y_negro_selenio", "Selenio", "Blanco y negro", "mono(0.3,0.6,0.1) sh(290,0.25) hi(40,0.07) con(0.35)", None),
    f("g_blanco_y_negro_platino", "Platino", "Blanco y negro", "mono(0.35,0.5,0.15) mi(38,0.14) fade(0.05) con(0.05)", None),
    f("g_blanco_y_negro_cianotipia", "Cianotipia", "Blanco y negro", "mono(0.4,0.5,0.1) sh(212,1.1) mi(212,0.5) hi(200,0.12) fade(0.04)", None),
    f("g_blanco_y_negro_prensa", "Prensa", "Blanco y negro", "mono(0.35,0.5,0.15) con(0.85) ev(0.1)", None),
    f("g_blanco_y_negro_cine_mudo", "Cine mudo", "Blanco y negro", "mono(0.2,0.6,0.2) fade(0.08) clip(0.05) mi(42,0.16) con(0.3)", None),
    f("g_blanco_y_negro_retrato_clasico", "Retrato clásico", "Blanco y negro", "mono(0.6,0.35,0.05) con(0.22) ev(0.1)", None),
    f("g_blanco_y_negro_niebla_gris", "Niebla gris", "Blanco y negro", "mono(0.3,0.55,0.15) fade(0.14) con(-0.25) ev(0.08)", None),
    // --- Retrato (etalonados) ---
    f("g_retrato_piel_dorada", "Piel dorada", "Retrato", "o(0,0.15,0.1) temp(0.2) hi(40,0.25) ev(0.1) con(0.12)", None),
    f("g_retrato_porcelana_fria", "Porcelana fría", "Retrato", "o(0,-0.3,0.2) r(0,-0.15) temp(-0.12) ev(0.18) hi(215,0.1)", None),
    f("g_retrato_luz_de_ventana", "Luz de ventana", "Retrato", "con(0.3) temp(0.1) sat(0.82) sh(215,0.18) ev(-0.04)", None),
    f("g_retrato_rembrandt", "Rembrandt", "Retrato", "con(0.55) temp(0.28) ev(-0.25) sh(25,0.3) sat(0.78)", None),
    f("g_retrato_rosa_empolvado", "Rosa empolvado", "Retrato", "hi(350,0.26) mi(350,0.1) sat(0.8) ev(0.16) fade(0.04)", None),
    f("g_retrato_mirada_intensa", "Mirada intensa", "Retrato", "con(0.4) o(0,-0.15) b(0,0.4) c(0,0.4) sat(0.9)", None),
    f("g_retrato_maquillaje_suave", "Maquillaje suave", "Retrato", "ev(0.2) r(-4,0.15,0.05) m(0,0.25) con(-0.08) o(0,-0.1,0.12)", None),
    f("g_retrato_contraluz", "Contraluz", "Retrato", "hi(38,0.45) fade(0.07) ev(0.15) sh(30,0.14) con(-0.05)", None),
    // --- Comida (etalonados) ---
    f("g_comida_trufa", "Trufa", "Comida", "temp(0.2) sh(22,0.35) con(0.35) sat(0.82) ev(-0.1)", None),
    f("g_comida_brunch", "Brunch", "Comida", "ev(0.28) temp(0.1) vib(0.3) r(0,0.15) g(0,0.1)", None),
    f("g_comida_picante", "Picante", "Comida", "r(4,0.45) o(-6,0.35) temp(0.22) con(0.3)", None),
    f("g_comida_huerto", "Huerto", "Comida", "g(8,0.45) vib(0.25) ev(0.12) temp(-0.03)", None),
    f("g_comida_mesa_oscura", "Mesa oscura", "Comida", "ev(-0.4) con(0.5) sat(0.9) temp(0.12) sh(25,0.2)", None),
    f("g_comida_sushi_bar", "Sushi bar", "Comida", "temp(-0.1) con(0.3) o(0,0.35) sat(0.9) ev(0.08)", None),
    f("g_comida_reposteria", "Repostería", "Comida", "ev(0.3) hi(345,0.18) sat(0.85) fade(0.04) temp(0.1)", None),
    f("g_comida_horno_de_lena", "Horno de leña", "Comida", "temp(0.48) o(0,0.25) con(0.35) sh(12,0.3) ev(-0.08)", None),
    // --- Paisaje (etalonados) ---
    f("g_paisaje_dron", "Dron", "Paisaje", "con(0.35) vib(0.45) b(-6,0.15,-0.1) g(6,0.1) ev(0.05)", None),
    f("g_paisaje_lago_alpino", "Lago alpino", "Paisaje", "c(6,0.5) b(-16,0.3) g(10,0.1) temp(-0.1) con(0.25)", None),
    f("g_paisaje_valle_brumoso", "Valle brumoso", "Paisaje", "fade(0.12) con(-0.2) temp(-0.1) sat(0.75) sh(210,0.22)", None),
    f("g_paisaje_trigo", "Trigo", "Paisaje", "y(-6,0.45) g(-35,0.1) temp(0.32) hi(46,0.3) con(0.18)", None),
    f("g_paisaje_acantilado", "Acantilado", "Paisaje", "sat(0.75) con(0.48) sh(205,0.28) b(0,0.15,-0.12)", None),
    f("g_paisaje_bosque_encantado", "Bosque encantado", "Paisaje", "g(22,0.15,-0.1) sh(170,0.45) hi(55,0.28) con(0.25) ev(-0.1)", None),
    f("g_paisaje_primera_luz", "Primera luz", "Paisaje", "hi(18,0.4) sh(245,0.28) ev(0.12) fade(0.03) vib(0.15)", None),
    f("g_paisaje_cielo_dramatico", "Cielo dramático", "Paisaje", "con(0.55) b(-4,0.25,-0.3) ev(-0.12) temp(0.05) vib(0.15)", None),
    // --- Noche (etalonados) ---
    f("g_noche_azul_metalico", "Azul metálico", "Noche", "temp(-0.45) sh(215,0.45) con(0.4) sat(0.8)", None),
    f("g_noche_club", "Club", "Noche", "sh(290,0.75) hi(330,0.25) con(0.35) vib(0.4)", None),
    f("g_noche_via_lactea", "Vía láctea", "Noche", "sh(255,0.55) hi(205,0.22) ev(0.18) vib(0.35) con(0.3)", None),
    f("g_noche_concierto", "Concierto", "Noche", "sh(265,0.6) r(0,0.5) hi(20,0.2) con(0.48) vib(0.3)", None),
    f("g_noche_luces_suaves", "Luces suaves", "Noche", "ev(0.2) fade(0.07) temp(0.14) hi(38,0.25) con(-0.08)", None),
    f("g_noche_noche_limpia", "Noche limpia", "Noche", "con(0.42) sat(0.9) temp(-0.12) ev(0.1) o(0,-0.2)", None),
];

/// Busca un filtro por su clave.
pub fn by_key(key: &str) -> Option<&'static Filter> {
    FILTERS.iter().find(|filter| filter.key == key)
}

/// Shaders GL de **textura pura**: no modifican el color, solo añaden
/// geometría/ruido sobre el fotograma (viñeta, grano, división RGB,
/// posterizar). El compositor los pinta como un pase real a pantalla completa
/// (puerto exacto de `gl-post.js`), por lo que su `css` de reserva —una
/// aproximación de color inventada solo para la vista previa y las miniaturas—
/// se omite en la exportación para no sumar un tono que el shader real no tiene.
pub fn is_pure_texture_gl(shader: &str) -> bool {
    matches!(shader, "vignette" | "grain" | "posterize" | "rgb-split")
}

/// ¿Existe la clave en la línea? (útil para validar `clip.filter`.)
pub fn is_valid(key: &str) -> bool {
    key == "none" || by_key(key).is_some()
}

/// Filtra por categoría y/o texto de búsqueda, como el panel.
pub fn search<'a>(category: Option<&str>, query: Option<&str>) -> Vec<&'a Filter> {
    let query = query.map(|q| q.trim().to_lowercase()).filter(|q| !q.is_empty());
    FILTERS
        .iter()
        .filter(|filter| match category {
            None | Some("Todos") => true,
            Some(cat) => filter.category == cat,
        })
        .filter(|filter| match &query {
            None => true,
            Some(q) => filter.label.to_lowercase().contains(q.as_str()),
        })
        .collect()
}

/// Clave de la línea que corresponde a un clip (para resaltar la tarjeta).
///
/// Los filtros GL viven en `clip.glFilter` y los de color en `clip.filter`;
/// los LUT heredados de proyectos antiguos no tienen equivalente propio.
pub fn line_key_for_clip(
    filter: &str,
    gl_filter: Option<&str>,
    lut: Option<&str>,
) -> Option<&'static str> {
    if let Some(shader) = gl_filter {
        return FILTERS.iter().find(|f| f.gl == Some(shader)).map(|f| f.key);
    }
    if lut.is_some() {
        return None;
    }
    if filter.is_empty() || filter == "none" {
        return None;
    }
    by_key(filter).map(|f| f.key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_has_the_expected_filters_and_categories() {
        assert_eq!(FILTERS.len(), 476);
        assert_eq!(CATEGORIES.len(), 38);
    }

    #[test]
    fn every_filter_belongs_to_a_listed_category() {
        for filter in FILTERS {
            assert!(
                CATEGORIES.contains(&filter.category),
                "{} tiene categoría desconocida {}",
                filter.key,
                filter.category
            );
            assert!(!filter.label.is_empty(), "{} sin nombre", filter.key);
            assert!(!filter.css.is_empty(), "{} sin css", filter.key);
        }
    }

    #[test]
    fn keys_and_labels_are_unique() {
        for (i, a) in FILTERS.iter().enumerate() {
            for b in FILTERS.iter().skip(i + 1) {
                assert_ne!(a.key, b.key, "clave repetida: {}", a.key);
                assert_ne!(a.label, b.label, "nombre repetido: {}", a.label);
            }
        }
    }

    #[test]
    fn seventeen_filters_use_the_gl_engine() {
        let count = FILTERS.iter().filter(|f| f.gl.is_some()).count();
        assert_eq!(count, 17);
    }

    #[test]
    fn texture_and_signature_categories_are_all_gl() {
        for filter in FILTERS.iter().filter(|f| f.category == "Textura" || f.category == "Firma") {
            assert!(filter.gl.is_some(), "{} debería ser GL", filter.key);
        }
    }

    #[test]
    fn the_js_keys_are_all_here() {
        // Claves que la app JS usa en proyectos existentes.
        for key in ["vivid", "warm", "mint", "mono", "noir", "vintage", "cyber", "forest", "burgundyHaze"] {
            assert!(is_valid(key), "falta {key}");
        }
        assert!(is_valid("none"));
        assert!(!is_valid("calabaza"));
    }

    #[test]
    fn search_filters_by_category_and_text() {
        assert_eq!(search(Some("Firma"), None).len(), 8);
        assert_eq!(search(Some("Todos"), None).len(), 476);
        assert_eq!(search(Some("Populares"), None).len(), 48);
        assert_eq!(search(None, Some("bor")).len(), 2); // "Bruma borgoña" y "Aurora boreal"
        assert_eq!(search(None, Some("BRUMA")).len(), 2); // "Bruma" (Clima) y "Bruma borgoña"
        assert_eq!(search(None, Some("nOIr")).len(), 3); // case-insensitive: "Noir", "Píxel noir" y "Neo-noir"
        assert!(search(Some("Neón"), Some("bruma")).is_empty());
    }

    #[test]
    fn line_key_resolves_gl_and_color_clips() {
        assert_eq!(line_key_for_clip("none", Some("bruma-borgona"), None), Some("burgundyHaze"));
        assert_eq!(line_key_for_clip("vivid", None, None), Some("vivid"));
        assert_eq!(line_key_for_clip("none", None, Some("assets/luts/x.png")), None);
        assert_eq!(line_key_for_clip("none", None, None), None);
        // Un shader que no esté en la línea no resuelve.
        assert_eq!(line_key_for_clip("none", Some("capcut-lut"), None), None);
    }
}
