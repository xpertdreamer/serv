use std::{io::{self, ErrorKind, Write}, net::TcpStream, num::NonZero};
use common::protocol::*;
use common::util::*;
use rodio::{DeviceSinkBuilder, Player, buffer::SamplesBuffer, MixerDeviceSink, cpal::SAMPLE_RATE_CD};
use crate::base::*;

type Args = Option<Vec<String>>;

const EMPTY: usize = 0;

pub fn get_input() -> Result<Args, InputError> {
    let mut buffer = String::new();

    match io::stdin().read_line(&mut buffer) {
        Err(e) if e.kind() == ErrorKind::Interrupted => Ok(None),
        Err(e) => Err(InputError::IoError(e)),
        Ok(EMPTY) => Ok(None),
        Ok(_) => {
            let result: Vec<String> = buffer
                .split_whitespace()
                .map(str::to_owned)
                .collect();
            if result.is_empty() {
                return Err(InputError::Empty);
            }
            Ok(Some(result))
        }
    }
}


// NOTE: lifetime annotations sucks
pub struct ClientShell {
    prompt: String,
    stream: TcpStream,
    _sink: MixerDeviceSink,
    sm_player: Player,
}

impl ClientShell {
    pub fn create(stream: TcpStream) -> Self {
        let sink = DeviceSinkBuilder::open_default_sink()
            .expect("default audio stream failed");
        Self {
            prompt: DEFAULT_PROMPT.into(),
            stream: stream,
            sm_player: Player::connect_new(sink.mixer()),
            _sink: sink
        }
    }

    pub fn change_prompt(&mut self, prompt: impl Into<String>) {
        self.prompt = prompt.into();
    }

    fn on_vec(&mut self, vec: Vec<f32>){
        println!("recieved vector with len {}", vec.len());
        let source = SamplesBuffer::new(
            NonZero::new(CHANNELS).unwrap(),
            NonZero::new(SAMPLE_RATE_CD).unwrap(),
            vec);
        self.sm_player.append(source);
        self.sm_player.play();
    }

    pub fn exchange(&mut self, name: impl Into<String>, args: Vec<impl Into<String>>) {
        let request: Message = Message::with_text(name, args);
        if !send_msg(&mut self.stream, &request) {
            eprintln!("{}", error("failed to send data"));
            return;
        }
        let mut answer: Message = Message::default();
        if !recv_msg(&mut self.stream, &mut answer) {
            eprintln!("{}", error("failed to recieve some bytes"));
            return;
        }

        match answer.kind() {
            RspKind::Text => {
                println!("{}", answer.body);
                #[allow(unused)]
                io::stdout().flush();
            },
            RspKind::VecFloat => match answer.as_vec() {
                Ok(o) => self.on_vec(o),
                Err(e) => eprintln!("{}", error(format!("bad: {}", e))),
            }
        }
    }

    pub fn daemon(&mut self) -> bool {
        print!("\n{} ", self.prompt);
        #[allow(unused)]
        io::stdout().flush();

        match get_input() {
            Ok(None) => return false,
            Err(InputError::IoError(_)) => return false,
            Err(InputError::Empty) => return false,
            Ok(Some(input)) => {
                let mut iter = input.into_iter();
                if let Some(cmd) = iter.next() {
                    self.exchange(cmd, iter.skip(1).collect());
                }
                true
            }
        }
    }
}
