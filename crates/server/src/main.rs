// TODO: logging

use std::net::TcpListener;
use std::io::{Error, ErrorKind};

use std::net::SocketAddr;
use std::time::SystemTime;
use musgen::gmmg::{generate_seq, generate_vec};
use rand::SeedableRng;
use rand::rngs::StdRng;
use socket2::{Domain, Protocol, Socket, Type};

use shell::sshell::*;
use common::{protocol::{Message, Mode}, util::error};
use common::protocol::recv_msg;

const SERVER_ADDRESS: &str = "127.0.0.1:4321";
const BACKLOG: i32 = 1;

fn reuse(addr: SocketAddr) -> std::io::Result<TcpListener> {
    let domain = if addr.is_ipv6() { Domain::IPV6 } else { Domain::IPV4 };
    let socket = Socket::new(domain, Type::STREAM, Some(Protocol::TCP))?;

    socket.set_reuse_address(true)?;
    socket.bind(&addr.into())?;
    socket.listen(BACKLOG)?;
    Ok(socket.into())
}

fn help_handler() -> String {
    String::from("Help:\n\thelp - show this message\n\twave - recieve wave-like vector")
}

fn wave_handler(args: &[&str]) -> Vec<f32> {
    eprintln!("DEBUG wave_handler args: {:?}", args);
    let mut args_iter = args.iter();
    let (Some(&mode_str), Some(&root_str), Some(&bpm_str)) = (args_iter.next(), args_iter.next(), args_iter.next()) else {
        return Vec::new();
    };
    let (Ok(mode), Ok(root), Ok(bpm)) = (Mode::try_from(mode_str), root_str.parse::<u8>(), bpm_str.parse::<u8>()) else {
        return Vec::new();
    };
    let seed: u64 = SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("Время пошло вспять")
        .as_secs();

    let g = musgen::gmmg::build_graph(root, mode, 48, 84, 1.5);
    let mut rng = StdRng::seed_from_u64(seed);
    let start = g.find(|&n| n == root).unwrap();
    let seq = generate_seq(&g, start, 10, &mut rng);
    generate_vec(&seq, bpm)
}

fn main() -> std::io::Result<()> {
    let addr: SocketAddr = SERVER_ADDRESS.parse().map_err(|e| Error::new(ErrorKind::InvalidInput, e))?;
    let listener = reuse(addr);
    let (mut sock, _) = listener?.accept()?;

    let cmds = vec![
        Command {
            name: String::from("help"),
            handler: help_handler,
        },
    ];

    let vcmds = vec![
        VecCommand {
            name: "wave".to_string(),
            handler: wave_handler,
        },
    ];

    let mut shell = match ServerShell::create(sock.try_clone()?, cmds, vcmds) {
        Some(v) => v,
        None => {
            panic!("{}", error("error occured while creating shell"));
        }
    };
    loop {
        let mut request = Message::default();
        if !recv_msg(&mut sock, &mut request) {
            break;
        }
        let mut args = Vec::new();
        args.push(format!("{:?}", request.mode));
        args.push(request.root.to_string());
        args.push(request.bpm.to_string());
        shell.execute(request.body, args);
    }

    Ok(())
}
