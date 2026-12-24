//! Lo que hay detrás del launcher: una escena de las de `tema::FONDOS`, tal cual en Inicio y casi
//! apagada detrás de las pantallas de trabajo. En Inicio van pasando solas, como los fondos de
//! pantalla de Windows, fundiéndose una con otra; en Ajustes se puede dejar una fija. Lo dibuja
//! `window_root::Backdrop`, una vista hermana del launcher, así que el pase no redibuja lo demás.
use super::{estilo::*, tema};
use crate::window_root::{Backdrop, Fondo};
use gpui::{
    div, img, linear_color_stop, linear_gradient, prelude::*, Animation, AnimationExt, Context,
    Div, ObjectFit, RenderImage, Task, Window,
};
use std::{
    sync::{Arc, Mutex},
    thread::JoinHandle,
    time::Duration,
};

/// Cada cuánto cambia la escena y cuánto tarda en fundirse con la siguiente.
const CADA: Duration = Duration::from_secs(14);
const FUNDIDO: Duration = Duration::from_millis(1600);
/// Lo que tarda en aparecer la primera, si la ventana se abrió antes de tenerla leída.
const ENTRADA: Duration = Duration::from_millis(280);

/// Una escena leída: su lugar en `tema::FONDOS` y sus píxeles.
type Leida = Option<(usize, Arc<RenderImage>)>;

/// La primera escena, que se lee mientras se abre la ventana ([`adelantar`]).
static ADELANTADA: Mutex<Option<JoinHandle<Leida>>> = Mutex::new(None);

/// El pase: la escena de ahora y, mientras se funde, la de antes. Solo esas dos están en memoria.
#[derive(Default)]
pub(crate) struct Pase {
    ahora: Leida,
    antes: Option<Arc<RenderImage>>,
    /// Cuántas veces ha cambiado: el nombre de cada fundido.
    cambios: usize,
    /// La de ahora está apareciendo.
    fundiendo: bool,
    /// Mientras se lee o se funde una escena no se empieza otra.
    ocupado: Option<Task<()>>,
    reloj: Option<Task<()>>,
}

fn leer(escena: usize) -> Option<Arc<RenderImage>> {
    let bytes = super::recursos::cargar(&format!("majestic/img/{}", tema::archivo_fondo(escena)))?;
    let mut foto = image::load_from_memory(bytes).ok()?.into_rgba8();
    // GPUI quiere los píxeles en azul, verde, rojo.
    for p in foto.pixels_mut() {
        p.0.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new([image::Frame::new(foto)])))
}

/// Empieza a leer la primera escena en otro hilo, antes de que haya ventana: son 4 millones de
/// píxeles y leerlos al dibujar por primera vez retrasaba la ventana. `fija`: la que guarda el
/// jugador en Ajustes.
pub(crate) fn adelantar(fija: Option<&str>) {
    let tema = std::env::var("MAJESTIC_TEMA").ok();
    let fija = tema
        .as_deref()
        .and_then(|t| t.split_once(','))
        .map(|(_, e)| e)
        .or(fija);
    let escena = fija.and_then(tema::escena).unwrap_or_else(primera);
    let hilo = std::thread::Builder::new()
        .name("fondo".into())
        .spawn(move || leer(escena).map(|f| (escena, f)));
    *ADELANTADA.lock().unwrap_or_else(|e| e.into_inner()) = hilo.ok();
}

/// Con qué escena se abre: cada vez una distinta, según la hora.
fn primera() -> usize {
    let ahora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    (ahora / 7) as usize % tema::FONDOS.len()
}

/// La escena que toca después de `ahora`; ninguna si hay una fija y ya está puesta.
fn siguiente(ahora: usize, fija: Option<usize>, pasa: bool) -> Option<usize> {
    match fija {
        Some(f) => (f != ahora).then_some(f),
        None => pasa.then_some((ahora + 1) % tema::FONDOS.len()),
    }
}

impl Pase {
    fn siguiente(&self, fija: Option<usize>, pasa: bool) -> Option<usize> {
        let (ahora, _) = self.ahora.as_ref()?;
        siguiente(*ahora, fija, pasa)
    }

    /// La primera: la que se adelantó, si ya está; si no, en cuanto llegue.
    fn empezar(&mut self, fija: Option<usize>, window: &mut Window, cx: &mut Context<Backdrop>) {
        let hilo = ADELANTADA.lock().unwrap_or_else(|e| e.into_inner()).take();
        match hilo {
            Some(hilo) if hilo.is_finished() => self.ahora = hilo.join().ok().flatten(),
            Some(hilo) => self.traer(move || hilo.join().ok().flatten(), window, cx),
            None => self.poner(fija.unwrap_or_else(primera), window, cx),
        }
    }

    pub fn poner(&mut self, escena: usize, window: &mut Window, cx: &mut Context<Backdrop>) {
        self.traer(move || leer(escena).map(|f| (escena, f)), window, cx);
    }

    /// Lee una escena en segundo plano y la funde con la que haya.
    fn traer(
        &mut self,
        leer: impl FnOnce() -> Leida + Send + 'static,
        window: &mut Window,
        cx: &mut Context<Backdrop>,
    ) {
        if self.ocupado.is_some() {
            return;
        }
        self.ocupado = Some(cx.spawn_in(window, async move |esto, cx| {
            let leida = cx.background_spawn(async move { leer() }).await;
            let _ = esto.update(cx, |b, cx| {
                if let Some(leida) = leida {
                    b.pase.antes = b.pase.ahora.replace(leida).map(|(_, f)| f);
                    b.pase.cambios += 1;
                    b.pase.fundiendo = true;
                    cx.notify();
                }
            });
            cx.background_executor()
                .timer(FUNDIDO + Duration::from_millis(200))
                .await;
            let _ = esto.update_in(cx, |b, window, cx| {
                b.pase.ocupado = None;
                b.pase.fundiendo = false;
                if let Some(vieja) = b.pase.antes.take() {
                    let _ = window.drop_image(vieja);
                }
                cx.notify();
            });
        }));
    }

    /// Lo que se ve, y el reloj que lo va cambiando.
    pub fn dibujar(
        &mut self,
        fondo: Fondo,
        fija: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Backdrop>,
    ) -> Div {
        if self.ahora.is_none() {
            self.empezar(fija, window, cx);
        }
        let otra = self.siguiente(fija, false);
        if let Some(otra) = otra {
            self.poner(otra, window, cx);
        }
        if self.reloj.is_none() {
            self.reloj = Some(cx.spawn_in(window, async move |esto, cx| {
                loop {
                    cx.background_executor().timer(CADA).await;
                    let sigue = esto.update_in(cx, |b, window, cx| {
                        let (enseña, fija) = b.a_la_vista();
                        // Sin nadie mirando no se gasta nada.
                        let pasa = enseña == Some(Fondo::Inicio) && window.is_window_active();
                        if let Some(otra) = b.pase.siguiente(fija, pasa) {
                            b.pase.poner(otra, window, cx);
                        }
                    });
                    if sigue.is_err() {
                        return;
                    }
                }
            }));
        }
        let hoja = || div().absolute().top_0().left_0().size_full();
        let foto = |f: &Arc<RenderImage>| {
            hoja().child(img(f.clone()).object_fit(ObjectFit::Cover).size_full())
        };
        let mut capas = hoja().overflow_hidden().bg(c(FONDO));
        if let Some(antes) = &self.antes {
            capas = capas.child(foto(antes));
        }
        if let Some((_, ahora)) = &self.ahora {
            // Fundiéndose con la de antes o, la primera, apareciendo.
            let tarda = if self.antes.is_some() {
                FUNDIDO
            } else {
                ENTRADA
            };
            capas = if self.fundiendo && !crate::motion::still() {
                capas.child(foto(ahora).with_animation(
                    ("fondo", self.cambios),
                    Animation::new(tarda).with_easing(gpui::ease_in_out),
                    |d, t| d.opacity(t),
                ))
            } else {
                capas.child(foto(ahora))
            };
        }
        match fondo {
            // Oscuro donde va la letra: a la izquierda y abajo.
            Fondo::Inicio => capas
                .child(hoja().bg(linear_gradient(
                    90.,
                    linear_color_stop(ca(FONDO, 0.80), 0.),
                    linear_color_stop(ca(FONDO, 0.), 0.62),
                )))
                .child(hoja().bg(linear_gradient(
                    0.,
                    linear_color_stop(ca(FONDO, 0.72), 0.),
                    linear_color_stop(ca(FONDO, 0.), 0.32),
                ))),
            Fondo::Trabajo => capas.child(hoja().bg(ca(FONDO, 0.86))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenes_take_turns_unless_one_is_kept() {
        let n = tema::FONDOS.len();
        assert_eq!(siguiente(0, None, true), Some(1));
        assert_eq!(siguiente(n - 1, None, true), Some(0));
        assert_eq!(siguiente(3, None, false), None);
        assert_eq!(siguiente(3, Some(1), false), Some(1));
        assert_eq!(siguiente(1, Some(1), true), None);
        assert!(primera() < n);
    }

    #[test]
    fn every_scene_decodes_at_the_same_shape() {
        for i in 0..tema::FONDOS.len() {
            let t = leer(i).unwrap().size(0);
            assert!(
                (t.width.0 as f32 / t.height.0 as f32 - 1.6).abs() < 0.01,
                "{i}: {t:?}"
            );
        }
    }
}
