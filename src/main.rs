use crate::vocabulary::create_vocabulary;
use datastore::{Datastore, SqlLiteDatastore};
use rusqlite::Result;
use std::io;

mod datastore;
mod error;
mod vocabulary;

fn main() -> Result<()> {
    let mut datastore = SqlLiteDatastore::create_in_memory().unwrap();
    // do stuff
    datastore
        .add_vocab(create_vocabulary("Street", "Strasse"))
        .unwrap();
    datastore
        .add_vocab(create_vocabulary("Neighbour", "Nachbar"))
        .unwrap();
    datastore
        .add_vocab(create_vocabulary("Cat", "Katze"))
        .unwrap();
    loop {
        let mut vocabulary = datastore
            .id_to_vocabulary(datastore.random_id().unwrap())
            .unwrap();
        println!("Enter translation for {}", vocabulary.vocabulary);
        let mut buffer = String::new();
        let stdin = io::stdin();
        stdin.read_line(&mut buffer).unwrap();
        if buffer.trim().is_empty() {
            return Ok(());
        }
        println!("Correctness: {}", vocabulary.check(buffer.trim()).unwrap());
        println!("Overall correctness: {}", vocabulary.correct);
        datastore.update_vocab(vocabulary).unwrap();
    }
}
