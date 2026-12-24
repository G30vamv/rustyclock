#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(non_snake_case, clippy::upper_case_acronyms)]

use std::{cell::Cell, ffi::c_void, fs, os::windows::process::CommandExt,
          path::PathBuf, process::Command, ptr::{null, null_mut}};

type P = *mut c_void;
type Proc = unsafe extern "system" fn(P, u32, usize, isize) -> isize;

#[repr(C)] struct WNDCLASSW { style: u32, proc_: Proc, a: i32, b: i32, inst: P, icon: P, cursor: P, brush: P, menu: *const u16, name: *const u16 }
#[repr(C)] struct MSG { hwnd: P, msg: u32, w: usize, l: isize, time: u32, x: i32, y: i32, extra: u32 }
#[repr(C)] struct POINT { x: i32, y: i32 }
#[repr(C)] struct SIZE { cx: i32, cy: i32 }
#[repr(C)] struct RECT { l: i32, t: i32, r: i32, b: i32 }
#[repr(C)] struct RectF { x: f32, y: f32, w: f32, h: f32 }
#[repr(C)] struct BLEND { op: u8, flags: u8, alpha: u8, format: u8 }
#[repr(C)] struct BMI { size: u32, w: i32, h: i32, planes: u16, bits: u16, rest: [u32; 6] }
#[repr(C)] struct WINDOWPOS { hwnd: P, after: isize, x: i32, y: i32, cx: i32, cy: i32, flags: u32 }
#[repr(C)] struct GdiInput { version: u32, debug: P, a: i32, b: i32 }
#[repr(C)] #[derive(Default)] struct SYSTEMTIME { year: u16, month: u16, dow: u16, day: u16, hour: u16, min: u16, sec: u16, ms: u16 }

#[link(name = "kernel32")] extern "system" {
    fn GetLocalTime(t: *mut SYSTEMTIME);
    fn GetModuleHandleW(n: *const u16) -> P;
}
#[link(name = "user32")] extern "system" {
    fn SetProcessDPIAware() -> i32;
    fn GetDpiForSystem() -> u32;
    fn RegisterClassW(c: *const WNDCLASSW) -> u16;
    fn CreateWindowExW(ex: u32, c: *const u16, n: *const u16, s: u32, x: i32, y: i32, w: i32, h: i32, parent: P, menu: P, inst: P, p: P) -> P;
    fn DefWindowProcW(h: P, m: u32, w: usize, l: isize) -> isize;
    fn GetMessageW(m: *mut MSG, h: P, a: u32, b: u32) -> i32;
    fn DispatchMessageW(m: *const MSG) -> isize;
    fn PostQuitMessage(c: i32);
    fn DestroyWindow(h: P) -> i32;
    fn SendMessageW(h: P, m: u32, w: usize, l: isize) -> isize;
    fn ReleaseCapture() -> i32;
    fn SetTimer(h: P, id: usize, ms: u32, f: P) -> usize;
    fn SetWindowPos(h: P, after: isize, x: i32, y: i32, cx: i32, cy: i32, f: u32) -> i32;
    fn GetWindowRect(h: P, r: *mut RECT) -> i32;
    fn GetSystemMetrics(i: i32) -> i32;
    fn LoadCursorW(i: P, n: usize) -> P;
    fn GetCursorPos(p: *mut POINT) -> i32;
    fn SetForegroundWindow(h: P) -> i32;
    fn CreatePopupMenu() -> P;
    fn AppendMenuW(m: P, f: u32, id: usize, t: *const u16) -> i32;
    fn TrackPopupMenu(m: P, f: u32, x: i32, y: i32, r: i32, h: P, rc: P) -> i32;
    fn DestroyMenu(m: P) -> i32;
    fn UpdateLayeredWindow(h: P, dst: P, pos: *const POINT, size: *const SIZE, src: P, origin: *const POINT, key: u32, blend: *const BLEND, f: u32) -> i32;
}
#[link(name = "gdi32")] extern "system" {
    fn CreateCompatibleDC(h: P) -> P;
    fn CreateDIBSection(dc: P, i: *const BMI, u: u32, bits: *mut *mut u8, s: P, o: u32) -> P;
    fn SelectObject(dc: P, o: P) -> P;
    fn DeleteObject(o: P) -> i32;
    fn DeleteDC(dc: P) -> i32;
}
#[link(name = "gdiplus")] extern "system" {
    fn GdiplusStartup(t: *mut usize, i: *const GdiInput, o: P) -> i32;
    fn GdipCreateBitmapFromScan0(w: i32, h: i32, stride: i32, f: i32, data: *mut u8, b: *mut P) -> i32;
    fn GdipGetImageGraphicsContext(i: P, g: *mut P) -> i32;
    fn GdipSetSmoothingMode(g: P, m: i32) -> i32;
    fn GdipSetTextRenderingHint(g: P, m: i32) -> i32;
    fn GdipScaleWorldTransform(g: P, x: f32, y: f32, order: i32) -> i32;
    fn GdipCreatePath(m: i32, p: *mut P) -> i32;
    fn GdipAddPathArc(p: P, x: f32, y: f32, w: f32, h: f32, a: f32, s: f32) -> i32;
    fn GdipClosePathFigure(p: P) -> i32;
    fn GdipCreateLineBrushFromRect(r: *const RectF, a: u32, b: u32, mode: i32, wrap: i32, br: *mut P) -> i32;
    fn GdipCreateSolidFill(c: u32, b: *mut P) -> i32;
    fn GdipCreatePen1(c: u32, w: f32, unit: i32, p: *mut P) -> i32;
    fn GdipFillPath(g: P, b: P, p: P) -> i32;
    fn GdipDrawPath(g: P, pen: P, p: P) -> i32;
    fn GdipCreateFontFamilyFromName(n: *const u16, c: P, f: *mut P) -> i32;
    fn GdipCreateFont(fam: P, size: f32, style: i32, unit: i32, f: *mut P) -> i32;
    fn GdipCreateStringFormat(flags: i32, lang: u16, f: *mut P) -> i32;
    fn GdipSetStringFormatAlign(f: P, a: i32) -> i32;
    fn GdipDrawString(g: P, s: *const u16, len: i32, font: P, r: *const RectF, fmt: P, br: P) -> i32;
    fn GdipDeleteBrush(b: P) -> i32;
    fn GdipDeletePen(p: P) -> i32;
    fn GdipDeletePath(p: P) -> i32;
    fn GdipDeleteFont(f: P) -> i32;
    fn GdipDeleteFontFamily(f: P) -> i32;
    fn GdipDeleteStringFormat(f: P) -> i32;
    fn GdipDeleteGraphics(g: P) -> i32;
    fn GdipDisposeImage(i: P) -> i32;
}

// (nombre, fondo arriba, fondo abajo, acento)
const TEMAS: [(&str, u32, u32, u32); 8] = [
    ("Carbón", 0x23252D, 0x101116, 0x8B9CFF),
    ("Océano", 0x123247, 0x08121F, 0x4FD8FF),
    ("Bosque", 0x17382E, 0x0A1714, 0x5CF0A8),
    ("Vino", 0x3D1A2B, 0x170B13, 0xFF7A9C),
    ("Ámbar", 0x2E251B, 0x13100C, 0xFFB454),
    ("Atardecer", 0x8A2D5C, 0x2B1055, 0xFFC27A),
    ("Aurora", 0x0F6B6E, 0x2A1A5E, 0x7CFFCB),
    ("Neón", 0x3A1C91, 0x0B0624, 0xFF5FD2),
];
const TAMANOS: [(&str, i32); 3] = [("Pequeño", 80), ("Mediano", 100), ("Grande", 135)];
const OPACIDADES: [(&str, i32); 3] = [("Sólido", 100), ("Cristal", 82), ("Muy transparente", 55)];
const CLAVE: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

#[derive(Clone, Copy)]
struct Ajustes { tema: i32, tam: i32, opac: i32, h24: i32, seg: i32, fecha: i32, encima: i32, x: i32, y: i32 }

thread_local!(static A: Cell<Ajustes> = Cell::new(cargar()));

fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

fn archivo() -> PathBuf {
    PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("rustyclock").join("config.txt")
}

fn cargar() -> Ajustes {
    let t = fs::read_to_string(archivo()).unwrap_or_default();
    let v: Vec<i32> = t.split_whitespace().filter_map(|n| n.parse().ok()).collect();
    let g = |i: usize, d: i32| v.get(i).copied().unwrap_or(d);
    Ajustes { tema: g(0, 0).clamp(0, 7), tam: g(1, 100).clamp(50, 200), opac: g(2, 100).clamp(20, 100),
              h24: g(3, 0), seg: g(4, 1), fecha: g(5, 1), encima: g(6, 0), x: g(7, 80), y: g(8, 80) }
}

fn guardar(a: Ajustes) {
    let f = archivo();
    if let Some(d) = f.parent() { let _ = fs::create_dir_all(d); }
    let _ = fs::write(f, format!("{} {} {} {} {} {} {} {} {}",
        a.tema, a.tam, a.opac, a.h24, a.seg, a.fecha, a.encima, a.x, a.y));
}

fn reg(args: &[&str]) -> bool {
    Command::new("reg").args(args).creation_flags(0x0800_0000)
        .output().map(|o| o.status.success()).unwrap_or(false)
}

fn alternar_arranque(activo: bool) {
    if activo {
        reg(&["delete", CLAVE, "/v", "rustyclock", "/f"]);
    } else if let Ok(exe) = std::env::current_exe() {
        let ruta = format!("\"{}\"", exe.display());
        reg(&["add", CLAVE, "/v", "rustyclock", "/t", "REG_SZ", "/d", &ruta, "/f"]);
    }
}

unsafe fn tarjeta(x: f32, y: f32, an: f32, al: f32, r: f32) -> P {
    let mut p = null_mut();
    GdipCreatePath(0, &mut p);
    let d = r * 2.0;
    GdipAddPathArc(p, x, y, d, d, 180.0, 90.0);
    GdipAddPathArc(p, x + an - d, y, d, d, 270.0, 90.0);
    GdipAddPathArc(p, x + an - d, y + al - d, d, d, 0.0, 90.0);
    GdipAddPathArc(p, x, y + al - d, d, d, 90.0, 90.0);
    GdipClosePathFigure(p);
    p
}

mod musica;

#[link(name = "kernel32")] extern "system" { fn GetTickCount64() -> u64; }
#[link(name = "shlwapi")] extern "system" { fn SHCreateMemStream(d: *const u8, n: u32) -> P; }
#[link(name = "gdiplus")] extern "system" {
    fn GdipCreateBitmapFromStream(s: P, b: *mut P) -> i32;
    fn GdipDrawImageRect(g: P, i: P, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipSetClipPath(g: P, p: P, m: i32) -> i32;
    fn GdipResetClip(g: P) -> i32;
    fn GdipSetStringFormatTrimming(f: P, t: i32) -> i32;
}

#[derive(Default)]
struct Anim {
    hora: String, antes: String, t_hora: u64,
    version: u32, t_cancion: u64,
    hay: bool, t_alto: u64,
    cancion: musica::Cancion,
    img: usize, flujo: usize,
}

thread_local!(static ANIM: std::cell::RefCell<Anim> = Default::default());
static MUSICA: std::sync::Once = std::sync::Once::new();

fn sin_musica() -> PathBuf { archivo().with_file_name("sin_musica") }
fn musica_activa() -> bool { !sin_musica().exists() }

// Progreso de 0 a 1 con frenado suave
fn suave(desde: u64, ahora: u64) -> f32 {
    let t = (ahora.saturating_sub(desde) as f32 / 420.0).min(1.0);
    1.0 - (1.0 - t).powi(3)
}

fn con_alfa(color: u32, a: f32) -> u32 {
    let base = (color >> 24) as f32;
    (color & 0x00FF_FFFF) | (((base * a) as u32) << 24)
}

unsafe fn relleno(g: P, color: u32, x: f32, y: f32, an: f32, al: f32) {
    let (p, mut b) = (tarjeta(x, y, an, al, al / 2.0), null_mut());
    GdipCreateSolidFill(color, &mut b);
    GdipFillPath(g, b, p);
    GdipDeleteBrush(b);
    GdipDeletePath(p);
}

unsafe fn texto(g: P, t: &str, fuente: &str, tam: f32, color: u32, r: RectF, alinear: i32) {
    let (mut fam, mut font, mut fmt, mut b) = (null_mut(), null_mut(), null_mut(), null_mut());
    if GdipCreateFontFamilyFromName(w(fuente).as_ptr(), null_mut(), &mut fam) != 0 {
        GdipCreateFontFamilyFromName(w("Segoe UI").as_ptr(), null_mut(), &mut fam);
    }
    GdipCreateFont(fam, tam, 0, 2, &mut font);
    GdipCreateStringFormat(0x5000, 0, &mut fmt); // una línea, sin recortar glifos
    GdipSetStringFormatAlign(fmt, alinear);
    GdipSetStringFormatTrimming(fmt, 3); // "…" si no cabe
    GdipCreateSolidFill(color, &mut b);
    let s = w(t);
    GdipDrawString(g, s.as_ptr(), -1, font, &r, fmt, b);
    GdipDeleteBrush(b);
    GdipDeleteStringFormat(fmt);
    GdipDeleteFont(font);
    GdipDeleteFontFamily(fam);
}

fn reloj(seg: f64) -> String {
    let s = seg.max(0.0) as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

unsafe fn dibujar(h: P) {
    MUSICA.call_once(|| musica::iniciar(musica_activa));
    ANIM.with(|an| pintar(h, &mut an.borrow_mut()));
}

// Punto blanco que marca por dónde va
unsafe fn punto(g: P, x: f32, y: f32) {
    relleno(g, 0xFFFFFFFF, x - 4.0, y - 4.0, 8.0, 8.0);
}

unsafe fn pintar(h: P, s: &mut Anim) {
    let a = A.with(Cell::get);
    let mut t = SYSTEMTIME::default();
    GetLocalTime(&mut t);
    let ahora = GetTickCount64();
    let (_, arriba, abajo, acento) = TEMAS[a.tema as usize];
    let color = 0xFF000000 | acento;

    // ¿Cambió la hora o la canción?
    let h12 = if a.h24 != 0 { t.hour } else { (t.hour + 11) % 12 + 1 };
    let hora = format!("{:02}:{:02}", h12, t.min);
    if hora != s.hora {
        s.antes = std::mem::replace(&mut s.hora, hora);
        s.t_hora = ahora;
    }
    let nueva = if musica_activa() { musica::ACTUAL.lock().unwrap().clone() } else { None };
    if nueva.is_some() != s.hay {
        s.hay = nueva.is_some();
        s.t_alto = ahora;
    }
    if let Some(c) = nueva {
        if c.version != s.version {
            s.version = c.version;
            s.t_cancion = ahora;
            if s.img != 0 {
                GdipDisposeImage(s.img as P);
                // Libera el flujo de la portada anterior (IUnknown::Release)
                let tabla = *(s.flujo as *const *const usize);
                let soltar: unsafe extern "system" fn(P) -> u32 = std::mem::transmute(*tabla.add(2));
                soltar(s.flujo as P);
                (s.img, s.flujo) = (0, 0);
            }
            if !c.portada.is_empty() {
                let flujo = SHCreateMemStream(c.portada.as_ptr(), c.portada.len() as u32);
                if !flujo.is_null() {
                    let mut img = null_mut();
                    GdipCreateBitmapFromStream(flujo, &mut img);
                    (s.img, s.flujo) = (img as usize, flujo as usize);
                }
            }
        }
        s.cancion = c;
    }

    let (p_hora, p_cancion, p_alto) =
        (suave(s.t_hora, ahora), suave(s.t_cancion, ahora), suave(s.t_alto, ahora));
    let abierto = if s.hay { p_alto } else { 1.0 - p_alto };

    let escala = GetDpiForSystem() as f32 / 96.0 * a.tam as f32 / 100.0;
    let an = 340.0f32;
    let base = if a.fecha != 0 { 130.0f32 } else { 108.0 };
    let al = base + 70.0 * abierto;
    let tam = SIZE { cx: (an * escala) as i32, cy: (al * escala) as i32 };

    let dc = CreateCompatibleDC(null_mut());
    let info = BMI { size: 40, w: tam.cx, h: -tam.cy, planes: 1, bits: 32, rest: [0; 6] };
    let mut bits = null_mut();
    let bmp = CreateDIBSection(dc, &info, 0, &mut bits, null_mut(), 0);
    let viejo = SelectObject(dc, bmp);
    let (mut img, mut g) = (null_mut(), null_mut());
    GdipCreateBitmapFromScan0(tam.cx, tam.cy, tam.cx * 4, 0xE200B, bits, &mut img);
    GdipGetImageGraphicsContext(img, &mut g);
    GdipSetSmoothingMode(g, 4);
    GdipSetTextRenderingHint(g, 4);
    GdipScaleWorldTransform(g, escala, escala, 0);

    // Fondo y borde
    let alfa = ((a.opac * 255 / 100) as u32) << 24;
    let caja = RectF { x: 0.0, y: 0.0, w: an, h: al };
    let p = tarjeta(0.5, 0.5, an - 1.0, al - 1.0, 26.0);
    let (mut b, mut pluma) = (null_mut(), null_mut());
    GdipCreateLineBrushFromRect(&caja, alfa | arriba, alfa | abajo, 1, 3, &mut b);
    GdipFillPath(g, b, p);
    GdipCreatePen1(0x30FFFFFF, 1.0, 2, &mut pluma);
    GdipDrawPath(g, pluma, p);
    GdipDeletePen(pluma);
    GdipDeleteBrush(b);
    GdipDeletePath(p);

    // Hora: solo se deslizan los dígitos que cambian
    let antes: Vec<char> = s.antes.chars().collect();
    let mut x = 16.0f32;
    for (i, c) in s.hora.chars().enumerate() {
        let ancho = if c == ':' { 28.0 } else { 60.0 };
        let digito = |c: char, dy: f32, op: f32| {
            texto(g, &c.to_string(), "Segoe UI Light", 112.0, con_alfa(0xFFFFFFFF, op),
                  RectF { x: x - 20.0, y: -31.0 + dy, w: ancho + 40.0, h: 155.0 }, 1);
        };
        match antes.get(i) {
            Some(&v) if v != c && p_hora < 1.0 => {
                digito(v, -18.0 * p_hora, 1.0 - p_hora);
                digito(c, 18.0 * (1.0 - p_hora), p_hora);
            }
            _ => digito(c, 0.0, 1.0),
        }
        x += ancho;
    }
    if a.h24 == 0 {
        texto(g, if t.hour < 12 { "AM" } else { "PM" }, "Segoe UI Semibold", 15.0, 0x99FFFFFF,
              RectF { x: 264.0, y: 20.0, w: 62.0, h: 22.0 }, 2);
    }
    if a.seg != 0 {
        texto(g, &format!("{:02}", t.sec), "Segoe UI Light", 34.0, color,
              RectF { x: 258.0, y: 54.0, w: 74.0, h: 46.0 }, 2);
    }
    if a.fecha != 0 {
        let dias = ["Domingo", "Lunes", "Martes", "Miércoles", "Jueves", "Viernes", "Sábado"];
        let meses = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio",
                     "agosto", "septiembre", "octubre", "noviembre", "diciembre"];
        let f = format!("{}, {} de {}", dias[t.dow as usize], t.day, meses[t.month as usize - 1]);
        texto(g, &f, "Segoe UI", 15.0, color, RectF { x: 17.0, y: 96.0, w: 292.0, h: 22.0 }, 0);
    }

    // Tarjeta de música
    if s.hay && abierto > 0.05 {
        let y = base - 10.0;
        let p = tarjeta(16.0, y, 308.0, 70.0 * abierto, 14.0 * abierto);
        let mut b = null_mut();
        GdipCreateSolidFill(con_alfa(0x30000000, abierto), &mut b);
        GdipFillPath(g, b, p);
        GdipDeleteBrush(b);
        GdipDeletePath(p);
        if abierto > 0.9 {
            let lado = 40.0 + 8.0 * p_cancion;
            let (cx, cy) = (48.0 - lado / 2.0, y + 35.0 - lado / 2.0);
            let marco = tarjeta(cx, cy, lado, lado, 10.0);
            if s.img != 0 {
                GdipSetClipPath(g, marco, 0);
                GdipDrawImageRect(g, s.img as P, cx, cy, lado, lado);
                GdipResetClip(g);
            } else {
                relleno(g, color, cx, cy, lado, lado);
            }
            GdipDeletePath(marco);
            let dx = 10.0 * (1.0 - p_cancion);
            texto(g, &s.cancion.titulo, "Segoe UI Semibold", 16.0, con_alfa(0xFFFFFFFF, p_cancion),
                  RectF { x: 80.0 + dx, y: y + 6.0, w: 236.0, h: 23.0 }, 0);
            texto(g, &s.cancion.artista, "Segoe UI", 13.0, con_alfa(color, p_cancion),
                  RectF { x: 80.0 + dx, y: y + 28.0, w: 236.0, h: 19.0 }, 0);

            // Progreso de la canción
            let c = &s.cancion;
            if c.duracion > 0.0 {
                let pasado = c.leido.map_or(0.0, |l| l.elapsed().as_secs_f64());
                let pos = (c.posicion + pasado).clamp(0.0, c.duracion);
                texto(g, &reloj(pos), "Segoe UI", 11.0, 0xB3FFFFFF,
                      RectF { x: 80.0, y: y + 49.0, w: 46.0, h: 16.0 }, 0);
                texto(g, &reloj(c.duracion), "Segoe UI", 11.0, 0xB3FFFFFF,
                      RectF { x: 270.0, y: y + 49.0, w: 46.0, h: 16.0 }, 2);
                let avance = (pos / c.duracion) as f32;
                relleno(g, 0x30FFFFFF, 128.0, y + 55.0, 140.0, 4.0);
                relleno(g, color, 128.0, y + 55.0, 4.0 + 136.0 * avance, 4.0);
                punto(g, 130.0 + 136.0 * avance, y + 57.0);
            }
        }
    }

    // Barra de segundos: se desvanece cuando hay música
    if abierto < 1.0 {
        let y = al - 13.0;
        relleno(g, con_alfa(0x26FFFFFF, 1.0 - abierto), 20.0, y, 300.0, 3.0);
        relleno(g, con_alfa(color, 1.0 - abierto), 20.0, y, 3.0 + 297.0 * t.sec as f32 / 59.0, 3.0);
    }

    let blend = BLEND { op: 0, flags: 0, alpha: 255, format: 1 };
    UpdateLayeredWindow(h, null_mut(), null(), &tam, dc, &POINT { x: 0, y: 0 }, 0, &blend, 2);
    GdipDeleteGraphics(g);
    GdipDisposeImage(img);
    SelectObject(dc, viejo);
    DeleteObject(bmp);
    DeleteDC(dc);
    // Cuadros rápidos solo mientras algo se anima; si no, una vez por segundo
    let animando = p_hora < 1.0 || p_alto < 1.0 || (s.hay && p_cancion < 1.0);
    SetTimer(h, 1, if animando { 16 } else { 1005 - t.ms as u32 }, null_mut());
}

unsafe fn item(m: P, id: usize, t: &str, marcado: bool) {
    AppendMenuW(m, if marcado { 8 } else { 0 }, id, w(t).as_ptr());
}

unsafe fn menu(h: P) {
    let mut a = A.with(Cell::get);
    let auto = reg(&["query", CLAVE, "/v", "rustyclock"]);
    let (m, temas, tams, opacs) = (CreatePopupMenu(), CreatePopupMenu(), CreatePopupMenu(), CreatePopupMenu());
    for (i, t) in TEMAS.iter().enumerate() { item(temas, 100 + i, t.0, a.tema == i as i32); }
    for (i, t) in TAMANOS.iter().enumerate() { item(tams, 200 + i, t.0, a.tam == t.1); }
    for (i, t) in OPACIDADES.iter().enumerate() { item(opacs, 300 + i, t.0, a.opac == t.1); }
    for (sub, t) in [(temas, "Tema"), (tams, "Tamaño"), (opacs, "Transparencia")] {
        AppendMenuW(m, 0x10, sub as usize, w(t).as_ptr());
    }
    AppendMenuW(m, 0x800, 0, null());
    item(m, 1, "Formato 24 horas", a.h24 != 0);
    item(m, 2, "Mostrar segundos", a.seg != 0);
    item(m, 3, "Mostrar fecha", a.fecha != 0);
    item(m, 6, "Mostrar música", musica_activa());
    item(m, 4, "Siempre encima", a.encima != 0);
    item(m, 5, "Arrancar con Windows", auto);
    AppendMenuW(m, 0x800, 0, null());
    item(m, 9, "Salir de rustyclock", false);

    let mut c = POINT { x: 0, y: 0 };
    GetCursorPos(&mut c);
    SetForegroundWindow(h);
    let id = TrackPopupMenu(m, 0x102, c.x, c.y, 0, h, null_mut()) as usize;
    DestroyMenu(m);
    match id {
        1 => a.h24 ^= 1,
        2 => a.seg ^= 1,
        3 => a.fecha ^= 1,
        4 => a.encima ^= 1,
        5 => alternar_arranque(auto),
        6 => {
            let f = sin_musica();
            if musica_activa() {
                if let Some(d) = f.parent() { let _ = fs::create_dir_all(d); }
                let _ = fs::write(f, "");
            } else {
                let _ = fs::remove_file(f);
            }
        }
        9 => { DestroyWindow(h); return; }
        100..=107 => a.tema = (id - 100) as i32,
        200..=202 => a.tam = TAMANOS[id - 200].1,
        300..=302 => a.opac = OPACIDADES[id - 300].1,
        _ => return,
    }
    A.with(|c| c.set(a));
    guardar(a);
    SetWindowPos(h, if a.encima != 0 { -1 } else { -2 }, 0, 0, 0, 0, 0x13);
    if a.encima == 0 { SetWindowPos(h, 1, 0, 0, 0, 0, 0x13); }
    dibujar(h);
}

unsafe extern "system" fn proc_(h: P, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        0x113 => dibujar(h),
        0x201 => { ReleaseCapture(); SendMessageW(h, 0xA1, 2, 0); } // arrastrar
        0x205 => menu(h),
        0x232 => { // guardar posición
            let mut r = RECT { l: 0, t: 0, r: 0, b: 0 };
            GetWindowRect(h, &mut r);
            let mut a = A.with(Cell::get);
            (a.x, a.y) = (r.l, r.t);
            A.with(|c| c.set(a));
            guardar(a);
        }
        0x46 => { // mantener pegado al escritorio
            if A.with(Cell::get).encima == 0 {
                let p = &mut *(lp as *mut WINDOWPOS);
                p.after = 1;
                p.flags &= !4;
            }
        }
        2 => PostQuitMessage(0),
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}

fn main() {
    unsafe {
        SetProcessDPIAware();
        let mut token = 0;
        GdiplusStartup(&mut token, &GdiInput { version: 1, debug: null_mut(), a: 0, b: 0 }, null_mut());
        let inst = GetModuleHandleW(null());
        let nombre = w("rustyclock");
        RegisterClassW(&WNDCLASSW { style: 0, proc_, a: 0, b: 0, inst, icon: null_mut(),
            cursor: LoadCursorW(null_mut(), 32512), brush: null_mut(), menu: null(), name: nombre.as_ptr() });
        let a = A.with(Cell::get);
        // Si la posición guardada quedó fuera de la pantalla, la corrige
        let (vx, vy) = (GetSystemMetrics(76), GetSystemMetrics(77));
        let x = a.x.clamp(vx, vx + GetSystemMetrics(78) - 100);
        let y = a.y.clamp(vy, vy + GetSystemMetrics(79) - 100);
        let h = CreateWindowExW(0x80080, nombre.as_ptr(), nombre.as_ptr(), 0x90000000,
            x, y, 340, 176, null_mut(), null_mut(), inst, null_mut());
        if a.encima != 0 { SetWindowPos(h, -1, 0, 0, 0, 0, 0x13); }
        dibujar(h);
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&m);
        }
    }
}