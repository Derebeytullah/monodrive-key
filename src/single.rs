//! Single-instance guard. A second launch (e.g. pressing the shortcut again) pings the
//! running instance and exits; the running instance toggles its window.

use interprocess::local_socket::{GenericNamespaced, ListenerOptions, Stream, prelude::*};
use std::io::Write;
use std::sync::mpsc::{Receiver, channel};

const NAME: &str = "monodrive-key.sock";

pub enum Instance {
    /// Another instance was running and has been notified.
    Secondary,
    /// We are the only instance; receives a message for every later launch.
    Primary(Receiver<()>),
}

pub fn acquire() -> Instance {
    let Ok(name) = NAME.to_ns_name::<GenericNamespaced>() else {
        return Instance::Primary(channel().1);
    };

    if let Ok(mut stream) = Stream::connect(name.clone()) {
        let _ = stream.write_all(b"toggle\n");
        return Instance::Secondary;
    }

    let (tx, rx) = channel();
    if let Ok(listener) = ListenerOptions::new().name(name).create_sync() {
        std::thread::spawn(move || {
            for conn in listener.incoming() {
                if conn.is_ok() && tx.send(()).is_err() {
                    break;
                }
            }
        });
    }
    Instance::Primary(rx)
}

/// Wakes the UI whenever another launch pings us.
pub fn forward_to_ui(rx: Receiver<()>, ctx: eframe::egui::Context) -> Receiver<()> {
    let (tx, ui_rx) = channel();
    std::thread::spawn(move || {
        while rx.recv().is_ok() {
            if tx.send(()).is_err() {
                break;
            }
            ctx.request_repaint();
        }
    });
    ui_rx
}
