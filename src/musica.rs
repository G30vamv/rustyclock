// Lee lo que suena desde los controles multimedia de Windows (sin internet)
use std::{sync::Mutex, thread, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager as Gestor,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Estado,
};
use windows::Storage::Streams::DataReader;

#[derive(Clone, Default)]
pub struct Cancion { pub titulo: String, pub artista: String, pub portada: Vec<u8>, pub version: u32,
    pub posicion: f64, pub duracion: f64, pub leido: Option<Instant> }

pub static ACTUAL: Mutex<Option<Cancion>> = Mutex::new(None);

// Devuelve (posición, duración) en segundos
fn tiempos(g: &Gestor) -> windows::core::Result<(f64, f64)> {
    let t = g.GetCurrentSession()?.GetTimelineProperties()?;
    let inicio = t.StartTime()?.Duration;
    let duracion = (t.EndTime()?.Duration - inicio) as f64 / 1e7;
    let mut posicion = (t.Position()?.Duration - inicio) as f64 / 1e7;
    // Las apps no informan cada segundo: se suma lo transcurrido desde el último aviso
    let ahora = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64()
        + 11_644_473_600.0;
    let pasado = ahora - t.LastUpdatedTime()?.UniversalTime as f64 / 1e7;
    if pasado > 0.0 && pasado < duracion {
        posicion += pasado;
    }
    Ok((posicion, duracion))
}

fn leer(g: &Gestor, previa: &Option<Cancion>) -> windows::core::Result<Option<Cancion>> {
    let s = g.GetCurrentSession()?;
    if s.GetPlaybackInfo()?.PlaybackStatus()? != Estado::Playing {
        return Ok(None);
    }
    let m = s.TryGetMediaPropertiesAsync()?.join()?;
    let titulo = m.Title()?.to_string();
    let artista = m.Artist()?.to_string();
    if titulo.is_empty() {
        return Ok(None);
    }
    // La portada solo se vuelve a leer si cambia la canción o aún faltaba
    if let Some(p) = previa {
        if p.titulo == titulo && p.artista == artista && !p.portada.is_empty() {
            return Ok(Some(p.clone()));
        }
    }
    let portada = (|| -> windows::core::Result<Vec<u8>> {
        let flujo = m.Thumbnail()?.OpenReadAsync()?.join()?;
        let n = flujo.Size()?.min(4_000_000) as u32;
        let lector = DataReader::CreateDataReader(&flujo)?;
        lector.LoadAsync(n)?.join()?;
        let mut datos = vec![0; n as usize];
        lector.ReadBytes(&mut datos)?;
        Ok(datos)
    })().unwrap_or_default();
    Ok(Some(Cancion { titulo, artista, portada, ..Default::default() }))
}

pub fn iniciar(activa: fn() -> bool) {
    thread::spawn(move || {
        let Ok(g) = Gestor::RequestAsync().and_then(|o| o.join()) else { return };
        let mut version = 0;
        loop {
            let previa = ACTUAL.lock().unwrap().clone();
            let mut nueva = if activa() { leer(&g, &previa).unwrap_or(None) } else { None };
            if let Some(n) = &mut nueva {
                let igual = previa.as_ref().is_some_and(|p| p.titulo == n.titulo
                    && p.artista == n.artista && p.portada.len() == n.portada.len());
                if !igual { version += 1; }
                n.version = version;
                (n.posicion, n.duracion) = tiempos(&g).unwrap_or_default();
                n.leido = Some(Instant::now());
            }
            *ACTUAL.lock().unwrap() = nueva;
            thread::sleep(Duration::from_secs(2));
        }
    });
}