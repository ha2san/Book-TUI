use crossterm::event::{self, Event as CrosstermEvent, KeyEvent, MouseEvent};
use std::io;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

#[allow(dead_code)] // Certains champs ne sont pas lus intentionnellement (Mouse, Resize)
#[derive(Debug, Clone, Copy)]
pub enum Event {
    Key(KeyEvent),
    Mouse(MouseEvent),
    Resize(u16, u16),
    Quit,
}

pub struct EventHandler {
    rx: mpsc::Receiver<Event>,
}

impl EventHandler {
    pub fn new(tick_rate: u64) -> Self {
        let tick_rate = Duration::from_millis(tick_rate);
        let (tx, rx) = mpsc::channel();

        thread::spawn(move || {
            let mut last_tick = Instant::now();
            loop {
                let timeout = tick_rate
                    .checked_sub(last_tick.elapsed())
                    .unwrap_or(tick_rate);

                if event::poll(timeout).unwrap_or(false) {
                    match event::read() {
                        Ok(CrosstermEvent::Key(e)) => {
                            if e.code == crossterm::event::KeyCode::Char('q')
                                && e.modifiers.contains(crossterm::event::KeyModifiers::CONTROL)
                            {
                                let _ = tx.send(Event::Quit);
                            } else {
                                let _ = tx.send(Event::Key(e));
                            }
                        }
                        Ok(CrosstermEvent::Mouse(e)) => {
                            let _ = tx.send(Event::Mouse(e));
                        }
                        Ok(CrosstermEvent::Resize(w, h)) => {
                            let _ = tx.send(Event::Resize(w, h));
                        }
                        _ => {}
                    }
                }

                if last_tick.elapsed() >= tick_rate {
                    last_tick = Instant::now();
                }
            }
        });

        Self { rx }
    }

    pub fn next(&mut self) -> io::Result<Option<Event>> {
        match self.rx.recv_timeout(Duration::from_millis(100)) {
            Ok(event) => Ok(Some(event)),
            Err(mpsc::RecvTimeoutError::Timeout) => Ok(None),
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                Err(io::Error::new(io::ErrorKind::BrokenPipe, "Channel disconnected"))
            }
        }
    }
}
