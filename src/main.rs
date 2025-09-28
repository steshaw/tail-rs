//
// From https://gist.github.com/szabgab/cccc47e11492f4576aa0567731c224b6
//

use std::{env, path::PathBuf};
use tokio::{
    fs::File,
    io::{AsyncBufReadExt, AsyncSeekExt, BufReader as AsyncBufReader, SeekFrom},
    time::{Duration, sleep},
};

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <filename>", args[0]);
        std::process::exit(1);
    }
    let filename = PathBuf::from(&args[1]);

    // Open file and seek to end
    let mut file = File::open(&filename).await.expect("Failed to open file");
    let _pos = file.seek(SeekFrom::End(0)).await.expect("Failed to seek");

    loop {
        sleep(Duration::from_millis(500)).await;
        let mut reader = AsyncBufReader::new(&mut file);
        let mut buf = String::new();
        while reader.read_line(&mut buf).await.expect("Failed to read line") > 0 {
            print!("{}", buf);
            buf.clear();
        }
        let _pos = reader.stream_position().await.expect("Failed to get position");
    }
}
