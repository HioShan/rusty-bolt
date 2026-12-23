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
pub fn lan_address(preferred: Option<String>) -> Option<String> {
    // Не переключаем работающую пару на другой интерфейс, например при включении VPN.
    if let Some(ip) = preferred.and_then(|text| private(&text).ok()) {
        if UdpSocket::bind((ip, 0)).is_ok() {
            return Some(ip.to_string());
        }
    }
    // Выбор сетевого интерфейса по таблице маршрутов, без отправки пакета.
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.168.1.1:42783").ok()?;
    let ip = socket.local_addr().ok()?.ip().to_string();
    private(&ip).ok().map(|_| ip)
}

// Запрос и ответ одинакового размера. В запросе нет ни ключа, ни имени,
// ни прогресса. Ответ содержит подтверждение адреса для проверки в Web Crypto.
const DISCOVERY_SIZE: usize = 48;
type Proof = [u8; 28];

fn query(nonce: [u8; 16]) -> [u8; DISCOVERY_SIZE] {
    let mut packet = [0; DISCOVERY_SIZE];
    packet[..4].copy_from_slice(b"RB1?");
    packet[4..20].copy_from_slice(&nonce);
    packet
}

fn reply(packet: &[u8], proof: &Proof) -> Option<[u8; DISCOVERY_SIZE]> {
    if packet.len() != DISCOVERY_SIZE || &packet[..4] != b"RB1?" || packet[20..] != [0; 28] {
        return None;
    }
    let mut response = [0; DISCOVERY_SIZE];
    response[..4].copy_from_slice(b"RB1!");
    response[4..20].copy_from_slice(&packet[4..20]);
    response[20..].copy_from_slice(proof);
    Some(response)
}

fn answer_one(socket: &UdpSocket, proof: &Proof) {
    let mut packet = [0; DISCOVERY_SIZE + 1];
    let Ok((size, from)) = socket.recv_from(&mut packet) else { return };
    if private(&from.ip().to_string()).is_ok() {
        if let Some(response) = reply(&packet[..size], proof) {
            let _ = socket.send_to(&response, from);
        }
    }
}

fn discover(nonce: [u8; 16]) -> std::io::Result<Vec<(String, Proof)>> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    socket.set_broadcast(true)?;
    socket.set_ttl(1)?;
    socket.set_read_timeout(Some(Duration::from_millis(100)))?;
    let request = query(nonce);
    let mut results = Vec::new();
    let mut packet = [0; DISCOVERY_SIZE + 1];
    // Повтор на случай, когда ПК как раз переоткрывал окно ожидания.
    for _ in 0..2 {
        socket.send_to(&request, (Ipv4Addr::BROADCAST, PORT))?;
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(480) && results.len() < 12 {
            let Ok((size, from)) = socket.recv_from(&mut packet) else { continue };
            let ip = from.ip().to_string();
            if from.port() != PORT
                || private(&ip).is_err()
                || size != DISCOVERY_SIZE
                || &packet[..4] != b"RB1!"
                || packet[4..20] != nonce
            {
                continue;
            }
            let mut proof = [0; 28];
            proof.copy_from_slice(&packet[20..size]);
            if !results.contains(&(ip.clone(), proof)) {
                results.push((ip, proof));
            }
        }
    }
    Ok(results)
}

#[tauri::command]
pub async fn lan_discover(nonce: [u8; 16]) -> Result<Vec<(String, Proof)>, String> {
    tauri::async_runtime::spawn_blocking(move || discover(nonce))
        .await
        .map_err(|_| OFFLINE)?
        .map_err(|_| OFFLINE.into())
}

fn connect(host: bool, address: &str, proof: Option<Proof>) -> Result<TcpStream, String> {
    let addr = SocketAddr::from((private(address)?, PORT));
    if !host {
        return TcpStream::connect_timeout(&addr, WAIT).map_err(|_| OFFLINE.into());
    }
    let listener =
        TcpListener::bind(addr).map_err(|_| "Не удалось открыть адрес ПК. Проверь адрес и порт 42783.")?;
    listener.set_nonblocking(true).map_err(|_| OFFLINE)?;
    // Если роутер или брандмауэр блокирует поиск, прямой обмен по TCP остаётся доступен.
    let discovery = proof.and_then(|proof| {
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, PORT)).ok()?;
        socket.set_nonblocking(true).ok()?;
        Some((socket, proof))
    });
    let start = Instant::now();
    while start.elapsed() < WAIT {
        if let Some((socket, proof)) = &discovery {
            answer_one(socket, proof);
        }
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
    proof: Option<Proof>,
) -> Result<[u8; 16], String> {
    let (socket, peer) = tauri::async_runtime::spawn_blocking(move || {
        let mut socket = connect(host, &address, proof)?;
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
    tauri::async_runtime::spawn_blocking(move || exchange(&mut socket, host, data)).await.map_err(|_| OFFLINE)?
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
    fn discovery_only_answers_complete_queries() {
        let mut request = query([7; 16]);
        let answer = reply(&request, &[9; 28]).unwrap();
        assert_eq!(&answer[..4], b"RB1!");
        assert_eq!(&answer[4..20], &[7; 16]);
        assert_eq!(&answer[20..], &[9; 28]);
        assert!(reply(&answer, &[9; 28]).is_none());
        assert!(reply(&request[..47], &[9; 28]).is_none());
        assert!(reply(&[0; 49], &[9; 28]).is_none());
        request[47] = 1;
        assert!(reply(&request, &[9; 28]).is_none());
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
