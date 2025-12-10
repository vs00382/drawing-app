use winit::event::{Event, WindowEvent, StartCause};
use winit::event_loop::EventLoop;
use winit::window::WindowAttributes;

fn main() {
    let event_loop = EventLoop::new().expect("Failed to create event loop");

    let mut window = None;

    let _ = event_loop.run(move |event, elwt| {
        match event {
            Event::NewEvents(cause) => {
                if let StartCause::Init = cause {
                    window = Some(elwt.create_window(WindowAttributes::default()).unwrap());
                }
            }

            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                println!("Close requested. Exiting.");
                elwt.exit();
            }

            Event::WindowEvent {
                event: WindowEvent::Resized(size),
                ..
            } => {
                println!("Resized to {:?}", size);
                if let Some(w) = &window {
                    w.request_redraw();
                }
            }

            _ => {}
        }
    });
}
