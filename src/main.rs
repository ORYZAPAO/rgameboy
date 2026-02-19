mod bus;
mod cartridge;
mod cpu;
mod gameboy;
mod interrupts;
mod ppu;
mod timer;

use cartridge::Cartridge;
use gameboy::GameBoy;
use ppu::{SCREEN_H, SCREEN_W};

use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::PixelFormatEnum;
use std::env;
use std::time::{Duration, Instant};

const SCALE: u32 = 3;

/// Check if an SDL event type value is known to the sdl2 crate 0.37.
/// Unknown types (e.g. from sdl2-compat/SDL3) would cause a panic in Event::from_ll.
fn is_known_sdl2_event_type(ty: u32) -> bool {
    matches!(
        ty,
        0           // FIRSTEVENT
        | 256..=263  // QUIT..LOCALECHANGED
        | 336        // DISPLAYEVENT
        | 512..=513  // WINDOWEVENT, SYSWMEVENT
        | 768..=773  // KEYDOWN..TEXTEDITING_EXT
        | 1024..=1027 // MOUSEMOTION..MOUSEWHEEL
        | 1536..=1543 // JOYAXISMOTION..JOYBATTERYUPDATED
        | 1616..=1625 // CONTROLLERAXISMOTION..CONTROLLERSENSORUPDATE
        | 1792..=1794 // FINGERDOWN..FINGERMOTION
        | 2048..=2050 // DOLLARGESTURE..MULTIGESTURE
        | 2304        // CLIPBOARDUPDATE
        | 4096..=4099 // DROPFILE..DROPCOMPLETE
        | 4352..=4353 // AUDIODEVICEADDED, AUDIODEVICEREMOVED
        | 4608        // SENSORUPDATE
        | 8192..=8193 // RENDER_TARGETS_RESET, RENDER_DEVICE_RESET
        | 32512       // POLLSENTINEL
        | 32768..=65535 // USEREVENT..LASTEVENT
    )
}

/// Poll SDL events, skipping unknown event types that would panic in sdl2 0.37.
/// This works around sdl2-compat (SDL3 compatibility layer) sending event types
/// that the sdl2 crate doesn't recognize.
fn poll_events_safe() -> Vec<Event> {
    let mut events = Vec::new();
    loop {
        let mut raw = std::mem::MaybeUninit::uninit();
        let has_event = unsafe { sdl2::sys::SDL_PollEvent(raw.as_mut_ptr()) };
        if has_event == 0 {
            break;
        }
        let raw = unsafe { raw.assume_init() };
        let event_type = unsafe { raw.type_ };
        if is_known_sdl2_event_type(event_type) {
            events.push(Event::from_ll(raw));
        }
    }
    events
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let cartridge = if args.len() > 1 {
        match Cartridge::load(&args[1]) {
            Ok(cart) => {
                println!("Loaded ROM: {}", cart.title());
                cart
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    } else {
        eprintln!("Usage: rgameboy <rom_file>");
        std::process::exit(1);
    };

    let mut gb = GameBoy::new(cartridge);

    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window(
            "rgameboy",
            SCREEN_W as u32 * SCALE,
            SCREEN_H as u32 * SCALE,
        )
        .position_centered()
        .build()
        .unwrap();

    let mut canvas = window.into_canvas().accelerated().build().unwrap();
    let texture_creator = canvas.texture_creator();
    let mut texture = texture_creator
        .create_texture_streaming(
            PixelFormatEnum::RGB24,
            SCREEN_W as u32,
            SCREEN_H as u32,
        )
        .unwrap();

    // event_pump is needed to initialize SDL event subsystem
    let _event_pump = sdl_context.event_pump().unwrap();
    let frame_duration = Duration::from_nanos(1_000_000_000 / 60);
    let mut last_serial_len: usize = 0;

    'running: loop {
        let frame_start = Instant::now();

        for event in poll_events_safe() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                _ => {}
            }
        }

        gb.run_frame();

        // Print new serial output (for test ROMs)
        let current_len = gb.bus.serial_output.len();
        if current_len > last_serial_len {
            for &ch in &gb.bus.serial_output[last_serial_len..current_len] {
                if ch.is_ascii() {
                    eprint!("{}", ch as char);
                }
            }
            last_serial_len = current_len;
        }

        // Upload frame buffer to texture
        texture
            .update(None, gb.frame_buffer(), SCREEN_W * 3)
            .unwrap();

        canvas.copy(&texture, None, None).unwrap();
        canvas.present();

        gb.clear_frame_ready();

        // Frame timing
        let elapsed = frame_start.elapsed();
        if elapsed < frame_duration {
            std::thread::sleep(frame_duration - elapsed);
        }
    }
}
