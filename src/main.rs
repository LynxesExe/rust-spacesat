//! Simulated Space Message Exchange System
use core::fmt;
use std::io;
use fmt::Display;

/// A space message, can be send to a space station and has some contents.
#[derive(Debug)]
struct Message {
    to: String,
    contents: String,
}

impl Message {
    fn new(to: String) -> Message {
        Message {
            to: to,
            contents: String::new()
        }
    }
}

impl Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Space message to: {}\n{}", self.to, self.contents)
    }
}

/// Using stdin, get the message recipient and save the message contents
fn compose_message() -> Message {
    let stdin = io::stdin();

    println!("Who will this message be sent to?");
    let mut message: Message = {
        let mut buff = String::new();
        match stdin.read_line(&mut buff) {
            Ok(_) => { Message::new(buff) },
            Err(_) => {
                buff = String::from("***CORRUPTED DESTINATION***");
                Message::new(buff)
            }
        }
    };
    dbg!(&message);

    loop {
        match stdin.read_line(&mut message.contents) {
            Ok(_usize) => {
                if message.contents.contains("\\EOF") {
                    break;
                }
            },
            Err(_err) => {
                eprintln!("An error has occurred while reading input");
                message.contents = String::from("***CORRUPTED MESSAGE***");
            }
        }
    }
    message
}

/// Print the message
fn print_message(msg: &Message) {
    println!("{}", msg);
}

/// Used to send message to other and receive yours
struct SpaceBuf {
    messages: Vec<Message>,
}

impl SpaceBuf {
    fn new() -> SpaceBuf {
        SpaceBuf { messages: vec![] }
    }

    /// Takes the message and stores into the space communication buffer!
    fn post(&mut self, msg: Message) {
        self.messages.push(msg);
    }

    /// Finds the messages for a space station and moves them
    fn recv(&mut self, to: &String) -> Vec<Message> {
        let found_messages = self.messages.extract_if(.., |message| {
            message.to == *to
        }).collect();
        found_messages
    }
}

fn main() {
    let mut space_buff = SpaceBuf::new();

    let message = compose_message();

    space_buff.post(message);

    let messages = space_buff.recv(&String::from("coolsat1"));

    for message in messages {
        print_message(&message);
    }

}
