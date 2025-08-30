use super::consoleformat::ConsoleColour;
use super::messages::OutgoingMessageIds;
use crate::protocol::hpacket::HPacket;
use std::collections::VecDeque;
use std::fmt::Debug;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Debug)]
pub(crate) struct GEarthConnection {
    socket: Arc<Mutex<Box<TcpStream>>>,
    queue: Arc<Mutex<VecDeque<u8>>>,
}

impl Clone for GEarthConnection {
    fn clone(&self) -> Self {
        let socket = self
            .socket
            .lock()
            .unwrap()
            .try_clone()
            .expect("Couldn't clone extension");
        let queue = self.queue.lock().unwrap().clone();
        GEarthConnection {
            socket: Arc::new(Mutex::new(Box::new(socket))),
            queue: Arc::new(Mutex::new(queue)),
        }
    }
}

impl GEarthConnection {
    pub fn new(port: String) -> Self {
        let con = TcpStream::connect(format!("127.0.0.1:{port}"))
            .expect("Couldn't connect to G-Earth...");
        con.set_nodelay(true)
            .expect("Couldn't set \"nodelay\" to true...");
        con.set_read_timeout(Some(Duration::from_millis(1)))
            .expect("Couldn't set \"read_timeout\" to 1 millisecond...");
        GEarthConnection {
            socket: Arc::new(Mutex::new(Box::new(con))),
            queue: Arc::default(),
        }
    }

    pub fn listen(&mut self) {
        let queue = self.queue.clone();
        let socket = self.socket.clone();
        thread::spawn(move || loop {
            let mut bytes = vec![0];
            {
                let mut sock_lock = socket.lock().unwrap();
                let _ = sock_lock.read_to_end(&mut bytes);
            }
            queue.lock().unwrap().push_back(bytes[0]);
        });
    }

    pub fn read(self, length: u64) -> Option<Vec<u8>> {
        let mut queue = self.queue.lock().unwrap();
        if queue.len() < length as usize {
            return Some(Default::default());
        }

        let mut bytes = Vec::with_capacity(length as usize);
        for _ in 0..length {
            let Some(byte) = queue.pop_front() else {
                return None;
            };
            bytes.push(byte);
        }

        Some(bytes)
    }

    pub fn write(self, bytes: Vec<u8>) {
        self.socket
            .lock()
            .unwrap()
            .write_all(&bytes[..])
            .expect("Couldn't write to socket");
    }

    pub fn write_to_console(self, s: String) {
        self.write_to_console_formatted(s, ConsoleColour::White)
    }

    pub fn write_to_console_formatted(self, s: String, colour: ConsoleColour) {
        let mut packet = HPacket::from_header_id(OutgoingMessageIds::EXTENSION_CONSOLE_LOG);
        packet.append(format!("[{colour}] {s}"));
        self.write(packet.get_bytes());
    }
}
