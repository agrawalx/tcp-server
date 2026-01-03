use std::{io::{self, BufReader,BufRead,Write}, net::{TcpListener, TcpStream}};
use std::thread;
use std::sync::{mpsc};
fn handle_client(mut stream: TcpStream,tx: mpsc::Sender<usize>) -> Result<(), io::Error> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    loop {
        line.clear();
        let bytes = reader.read_line(&mut line)?; 
        if bytes == 0 {
            break
        }
        tx.send(line.len()).unwrap(); 
        stream.write_all(line.as_bytes())?;
    }
    
    Ok(())
}

fn main() -> Result<(), io::Error> {
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    let (tx,rx) = mpsc::channel(); 
    thread::spawn(move || {
        let mut log = vec![];
        while let Ok(len) = rx.recv() {
            log.push(len); 
            println!("{:?}", log); 
        }
    }); 

    for stream in listener.incoming() {
        let s_stream = stream?; 
        let tx_clone = tx.clone(); 
        thread::spawn(move || {
            handle_client(s_stream, tx_clone).unwrap(); 
        });
    }
    Ok(())
}