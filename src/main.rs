//! Simulated Space Message Exchange System
use core::fmt;
use std::{io, process::exit};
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

    println!("Write your message");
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

fn receive_messages(space_buff: &mut SpaceBuf) {
    let stdin = io::stdin();

    println!("Identify yourself");
    let mut to = String::new();
    stdin.read_line(&mut to).unwrap(); // To lazy to deal with this now

    let messages = space_buff.recv(&to);
    for message in messages {
        print_message(&message);
    }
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

/// Represent and control the program next action
enum ProgramState {
    INSTRUCTIONS,
    SEND,
    RECEIVE,
    QUIT,
}

impl ProgramState {
    fn understand_command(command: &String) -> ProgramState {
        match command.trim().to_lowercase().as_str() {
            "send" | "s" => { ProgramState::SEND },
            "receive" | "recv" | "r" => { ProgramState::RECEIVE },
            "quit" | "q" => { ProgramState::QUIT },
            _ => { ProgramState::INSTRUCTIONS },
        }
    }
}

fn print_instructions() {
    const INSTRUCTIONS: &'static str = "\
        Welcome to the interstellar space messaging system!

        This advanced system allows you to safely send and receive messages across space stations!

        Use the following commands and then follow the instructions on screen to interact with the SpaceBuffer!

        Quit > Log off from the Interstellar space communication system.
        Send > Compose a message and send it into the vastness of space!
        Receive > Read the messages of your space friends.
        <anything else> > Re-read these instructions, perhaps they were unclear the first time.
    ";
    println!("{}", INSTRUCTIONS);
}

fn main() {
    let mut space_buff = SpaceBuf::new();
    let stdin = io::stdin();

    print_instructions();

    loop {
        println!("Awaiting instructions...");

        let mut command = String::new();
        stdin.read_line(&mut command).unwrap();
        let state = ProgramState::understand_command(&command);

        match state {
            ProgramState::QUIT => exit(0),
            ProgramState::SEND => space_buff.post(compose_message()),
            ProgramState::RECEIVE => receive_messages(&mut space_buff),
            ProgramState::INSTRUCTIONS => print_instructions(),
        };
    }

}
