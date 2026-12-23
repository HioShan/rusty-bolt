//! Прямой обмен в домашней сети. Сокет живёт только на время одной попытки.
//! Ключ остаётся в интерфейсе. Здесь передаются случайные числа и шифротекст.
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const PORT: u16 = 42783;
const LIMIT: usize = 2 * 1024 * 1024;
const WAIT: Duration = Duration::from_secs(4);
const OFFLINE: &str = "Нет связи. Проверь адрес ПК, общую сеть Wi-Fi и доступ к порту 42783.";
const INVALID: &str = "Не удалось прочитать данные второго устройства.";

#[derive(Default)]
pub struct Link(Mutex<Option<(TcpStream, bool, Instant)>>);

fn private(address: &str) -> Result<Ipv4Addr, String> {
    address
        .parse::<Ipv4Addr>()
        .ok()
        .filter(Ipv4Addr::is_private)
        .ok_or_else(|| "Укажи локальный IPv4-адрес компьютера.".into())
}

#[tauri::command]
pub fn lan_address() -> Option<String> {
    // Выбор сетевого интерфейса по таблице маршрутов, без отправки пакета.
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.168.1.1:42783").ok()?;
    let ip = socket.local_addr().ok()?.ip().to_string();
    private(&ip).ok().map(|_| ip)
}

fn connect(host: bool, address: &str) -> Result<TcpStream, String> {
    let addr = SocketAddr::from((private(address)?, PORT));
    if !host {
        return TcpStream::connect_timeout(&addr, WAIT).map_err(|_| OFFLINE.into());
    }
    let listener = TcpListener::bind(addr)
        .map_err(|_| "Не удалось открыть адрес ПК. Проверь адрес и порт 42783.")?;
    listener.set_nonblocking(true).map_err(|_| OFFLINE)?;
    let start = Instant::now();
    while start.elapsed() < WAIT {
        match listener.accept() {
            Ok((socket, peer)) if private(&peer.ip().to_string()).is_ok() => return Ok(socket),
            Err(error) if error.kind() != std::io::ErrorKind::WouldBlock => {
                return Err(OFFLINE.into());
            }
            _ => std::thread::sleep(Duration::from_millis(80)),
        }
    }
    Err("Жду второе устройство…".into())
}

fn hello(socket: &mut TcpStream, nonce: [u8; 16]) -> Result<[u8; 16], String> {
    socket.set_read_timeout(Some(WAIT)).map_err(|_| OFFLINE)?;
    socket.set_write_timeout(Some(WAIT)).map_err(|_| OFFLINE)?;
    socket.write_all(&nonce).map_err(|_| OFFLINE)?;
    let mut peer = [0; 16];
    socket.read_exact(&mut peer).map_err(|_| OFFLINE)?;
    Ok(peer)
}

#[tauri::command]
pub async fn lan_begin(
    link: tauri::State<'_, Link>,
    host: bool,
    address: String,
    nonce: [u8; 16],
) -> Result<[u8; 16], String> {
    let (socket, peer) = tauri::async_runtime::spawn_blocking(move || {
        let mut socket = connect(host, &address)?;
        let peer = hello(&mut socket, nonce)?;
        Ok::<_, String>((socket, peer))
    })
    .await
    .map_err(|_| OFFLINE)??;
    *link.0.lock().map_err(|_| OFFLINE)? = Some((socket, host, Instant::now()));
    Ok(peer)
}

fn exchange(socket: &mut TcpStream, host: bool, data: String) -> Result<String, String> {
    if data.len() > LIMIT {
        return Err("Для передачи доступно до 2 МБ.".into());
    }
    let send = |stream: &mut TcpStream| {
        stream.write_all(&(data.len() as u32).to_be_bytes())?;
        stream.write_all(data.as_bytes())
    };
    if !host {
        send(socket).map_err(|_| OFFLINE)?;
    }
    let mut size = [0; 4];
    socket.read_exact(&mut size).map_err(|_| INVALID)?;
    let length = u32::from_be_bytes(size) as usize;
    if !(1..=LIMIT).contains(&length) {
        return Err(INVALID.into());
    }
    let mut buffer = vec![0; length];
    let start = Instant::now();
    let mut read = 0;
    while read < length {
        if start.elapsed() > WAIT {
            return Err(OFFLINE.into());
        }
        let count = socket.read(&mut buffer[read..]).map_err(|_| OFFLINE)?;
        if count == 0 {
            return Err(INVALID.into());
        }
        read += count;
    }
    if host {
        send(socket).map_err(|_| OFFLINE)?;
    }
    String::from_utf8(buffer).map_err(|_| INVALID.into())
}

#[tauri::command]
pub async fn lan_finish(link: tauri::State<'_, Link>, data: String) -> Result<String, String> {
    let (mut socket, host, start) = link.0.lock().map_err(|_| OFFLINE)?.take().ok_or(OFFLINE)?;
    if start.elapsed() > WAIT {
        return Err(OFFLINE.into());
    }
    tauri::async_runtime::spawn_blocking(move || exchange(&mut socket, host, data))
        .await
        .map_err(|_| OFFLINE)?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_addresses_only() {
        assert!(private("192.168.12.4").is_ok());
        assert!(private("example.org").is_err());
        assert!(private("8.8.8.8").is_err());
        assert!(private("127.0.0.1").is_err());
    }
    #[test]
    fn both_devices_receive_data() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let pc = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            assert_eq!(hello(&mut socket, [1; 16]).unwrap(), [2; 16]);
            exchange(&mut socket, true, "pc".into()).unwrap()
        });
        let mut phone = TcpStream::connect(addr).unwrap();
        assert_eq!(hello(&mut phone, [2; 16]).unwrap(), [1; 16]);
        assert_eq!(exchange(&mut phone, false, "phone".into()).unwrap(), "pc");
        assert_eq!(pc.join().unwrap(), "phone");
    }
}
