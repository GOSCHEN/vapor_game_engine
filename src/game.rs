//! Game runtime: `Game` trait + browser wiring (RAF loop, input listeners).
//!
//! You don't normally call [`run_game`] yourself — the [`start_game!`] macro
//! generates the `#[wasm_bindgen]` entry point that calls it for you.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{KeyboardEvent, PointerEvent, WheelEvent};

use crate::App;

/// Implement this for your game struct, then plug it into the runtime via
/// [`start_game!`](crate::start_game).
pub trait Game: 'static {
    /// One-shot setup: register meshes/materials, configure camera, spawn the
    /// initial scene. Called once before the first frame.
    fn setup(&mut self, app: &mut App);

    /// Per-frame logic. `app.dt()` gives elapsed seconds since the previous
    /// frame (clamped to ≤ 0.1). Mutate sprites/nodes here.
    fn update(&mut self, app: &mut App);
}

/// Boot the game runtime for a `Game + Default` implementation against the
/// canvas with id `canvas_id`.
pub fn run_game<G: Game + Default>(canvas_id: &str) -> Result<(), JsValue> {
    let app = App::new(canvas_id)?;
    let mut game = G::default();
    let mut app = app;
    game.setup(&mut app);
    let state = Rc::new(RefCell::new((app, game)));
    install_listeners(canvas_id, &state)?;
    spawn_raf_loop(state);
    Ok(())
}

fn install_listeners<G: Game>(
    canvas_id: &str,
    state: &Rc<RefCell<(App, G)>>,
) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("no window"))?;
    let document = window
        .document()
        .ok_or_else(|| JsValue::from_str("no document"))?;
    let canvas = document
        .get_element_by_id(canvas_id)
        .ok_or_else(|| JsValue::from_str("canvas missing"))?
        .dyn_into::<web_sys::HtmlCanvasElement>()
        .map_err(|_| JsValue::from_str("element not a canvas"))?;

    // pointer down
    {
        let state = state.clone();
        let canvas_for_cb = canvas.clone();
        let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |ev: PointerEvent| {
            let (px, py) = canvas_pointer(&canvas_for_cb, &ev);
            if let Ok(mut s) = state.try_borrow_mut() {
                s.0.engine().handle_pointer(px, py, 1, ev.button() as f32);
            }
        });
        canvas.add_event_listener_with_callback("pointerdown", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }
    // pointer up
    {
        let state = state.clone();
        let canvas_for_cb = canvas.clone();
        let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |ev: PointerEvent| {
            let (px, py) = canvas_pointer(&canvas_for_cb, &ev);
            if let Ok(mut s) = state.try_borrow_mut() {
                s.0.engine().handle_pointer(px, py, 2, ev.button() as f32);
            }
        });
        canvas.add_event_listener_with_callback("pointerup", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }
    // pointer move
    {
        let state = state.clone();
        let canvas_for_cb = canvas.clone();
        let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |ev: PointerEvent| {
            let (px, py) = canvas_pointer(&canvas_for_cb, &ev);
            if let Ok(mut s) = state.try_borrow_mut() {
                s.0.engine().handle_pointer(px, py, 0, 0.0);
            }
        });
        canvas.add_event_listener_with_callback("pointermove", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }
    // wheel
    {
        let state = state.clone();
        let cb = Closure::<dyn FnMut(WheelEvent)>::new(move |ev: WheelEvent| {
            ev.prevent_default();
            if let Ok(mut s) = state.try_borrow_mut() {
                s.0.engine().handle_pointer(0.0, ev.delta_y() as f32, 3, 0.0);
            }
        });
        canvas.add_event_listener_with_callback("wheel", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }
    // keydown / keyup at window scope so focus doesn't matter
    {
        let state = state.clone();
        let cb = Closure::<dyn FnMut(KeyboardEvent)>::new(move |ev: KeyboardEvent| {
            if let Ok(mut s) = state.try_borrow_mut() {
                s.0.engine().handle_key(&ev.code(), true);
            }
        });
        window.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }
    {
        let state = state.clone();
        let cb = Closure::<dyn FnMut(KeyboardEvent)>::new(move |ev: KeyboardEvent| {
            if let Ok(mut s) = state.try_borrow_mut() {
                s.0.engine().handle_key(&ev.code(), false);
            }
        });
        window.add_event_listener_with_callback("keyup", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }
    // resize: keep canvas backing size in lockstep with its CSS size, then
    // forward to the engine so viewport + camera aspect re-sync.
    {
        let state = state.clone();
        let canvas_for_cb = canvas.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            sync_canvas_size(&canvas_for_cb);
            if let Ok(mut s) = state.try_borrow_mut() {
                s.0.resize();
            }
        });
        window.add_event_listener_with_callback("resize", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }
    // One-time initial size sync.
    sync_canvas_size(&canvas);
    if let Ok(mut s) = state.try_borrow_mut() {
        s.0.resize();
    }
    Ok(())
}

fn canvas_pointer(canvas: &web_sys::HtmlCanvasElement, ev: &PointerEvent) -> (f32, f32) {
    let rect = canvas.get_bounding_client_rect();
    let w = rect.width().max(1.0) as f32;
    let h = rect.height().max(1.0) as f32;
    let backing_w = canvas.width().max(1) as f32;
    let backing_h = canvas.height().max(1) as f32;
    let cx = (ev.client_x() as f32 - rect.left() as f32) * (backing_w / w);
    let cy = (ev.client_y() as f32 - rect.top() as f32) * (backing_h / h);
    (cx, cy)
}

fn sync_canvas_size(canvas: &web_sys::HtmlCanvasElement) {
    let rect = canvas.get_bounding_client_rect();
    let dpr = web_sys::window()
        .map(|w| w.device_pixel_ratio())
        .unwrap_or(1.0)
        .max(1.0);
    let w = (rect.width() * dpr).round().max(1.0) as u32;
    let h = (rect.height() * dpr).round().max(1.0) as u32;
    if canvas.width() != w {
        canvas.set_width(w);
    }
    if canvas.height() != h {
        canvas.set_height(h);
    }
}

fn spawn_raf_loop<G: Game>(state: Rc<RefCell<(App, G)>>) {
    let f: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
    let g = f.clone();
    let mut last: Option<f64> = None;
    *g.borrow_mut() = Some(Closure::<dyn FnMut(f64)>::new(move |now: f64| {
        let dt = match last {
            Some(prev) => ((now - prev) / 1000.0) as f32,
            None => 0.0,
        };
        last = Some(now);
        let dt = dt.clamp(0.0, 0.1);
        if let Ok(mut s) = state.try_borrow_mut() {
            let (app, game) = &mut *s;
            app.begin_frame(dt);
            game.update(app);
            if let Err(e) = app.render() {
                web_sys::console::error_1(&e);
            }
        }
        if let Some(cb) = f.borrow().as_ref() {
            let _ = web_sys::window()
                .unwrap()
                .request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }));
    let _ = web_sys::window()
        .unwrap()
        .request_animation_frame(g.borrow().as_ref().unwrap().as_ref().unchecked_ref());
}

/// Generates a `#[wasm_bindgen]` entry point named `vapor_start` that boots
/// your game against `<canvas id="vapor-canvas">`. Pass a different id by
/// using `start_game!(MyGame, "my-canvas")`.
///
/// ```ignore
/// use vapor_game_engine::prelude::*;
/// #[derive(Default)]
/// struct MyGame;
/// impl Game for MyGame {
///     fn setup(&mut self, _: &mut App) {}
///     fn update(&mut self, _: &mut App) {}
/// }
/// vapor_game_engine::start_game!(MyGame);
/// ```
#[macro_export]
macro_rules! start_game {
    ($game:ty) => {
        $crate::start_game!($game, "vapor-canvas");
    };
    ($game:ty, $canvas_id:expr) => {
        // Requires `wasm-bindgen` in your Cargo.toml — attribute macros resolve
        // at the call site, so the macro can't smuggle its own re-export here.
        #[::wasm_bindgen::prelude::wasm_bindgen(start)]
        pub fn __vapor_game_start() -> ::core::result::Result<(), ::wasm_bindgen::JsValue> {
            $crate::run_game::<$game>($canvas_id)
        }
    };
}
