#![feature(mpmc_channel)]


use blown_queue::BlownQueue;
use blown_queue::MpmcPortionQueue;

mod queue;
mod turning_grille;

use queue::StdTextbookPortionQueue;
use queue::ParkingLotTextbookPortionQueue;
use queue::SyncMpmcPortionQueue;
use turning_grille::NOT_CAPITAL_ENGLISH_LETTERS_RE;
use turning_grille::Grille;
use turning_grille::TurningGrilleCracker;
use turning_grille::TurningGrilleCrackerImplDetails;
use turning_grille::TurningGrilleCrackerProducerConsumer;
use turning_grille::TurningGrilleCrackerSyncless;
use turning_grille::TurningGrilleCrackerSerial;

use std::fs::read_to_string;
use std::string::String;
use std::str::Lines;
use std::env;
use std::thread::available_parallelism;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::sync::LazyLock;
use std::thread;
use std::thread::JoinHandle;
use std::time;
use std::collections::BTreeSet;


const CIPHER_TEXT_PATH: &str = "encrypted_msg.txt";
const CLEAR_TEXT_PATH: &str = "decrypted_msg.txt";


static VERBOSE: LazyLock<bool> = LazyLock::new(||
{
    env::var("VERBOSE").is_ok() && env::var("VERBOSE").unwrap().eq_ignore_ascii_case("true")
});


fn heat_cpu()
{
    let cpu_count: usize = available_parallelism().unwrap().get();
    let mut worker_threads: Vec<JoinHandle<_>> = Vec::new();
    
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    
    for _i in 0..cpu_count
    {
        let stop = stop.clone();
        worker_threads.push(thread::spawn(move ||
            {
                while !stop.load(Ordering::Relaxed)
                {
                }
            }));
    }
    
    thread::sleep(time::Duration::from_secs(60));
    stop.store(true, Ordering::Relaxed);
    
    for worker_thread in &mut worker_threads.into_iter()
    {
        worker_thread.join().unwrap();
    }
}

fn main()
{
    let cipher_file_content: String = read_to_string(CIPHER_TEXT_PATH).unwrap();
    let mut cipher_file_lines: Lines = cipher_file_content.lines();
    let cipher_text: String = cipher_file_lines.next().unwrap().to_string();
    let min_detected_word_count: usize = cipher_file_lines.next().unwrap().parse().unwrap();
    
    let clear_text: String = read_to_string(CLEAR_TEXT_PATH).unwrap().lines().next().unwrap().to_string();
    let clear_text: String = clear_text.to_uppercase();
    let clear_text: String = NOT_CAPITAL_ENGLISH_LETTERS_RE.replace_all(&clear_text, "").to_string();
    
    let args: Vec<String> = env::args().collect();
    let arg: &str = 
        if args.len() >= 2
        {
            &args[1]
        }
        else
        {
            "syncless"
        };
    
    let cpu_count: usize = available_parallelism().unwrap().get();
    let cracker_impl_details: Box<dyn TurningGrilleCrackerImplDetails> = 
        match arg
        {
            "concurrent_bounded" =>
            {
                let initial_consumer_count: usize = cpu_count * 3;
                let producer_count: usize = cpu_count;
                let max_queue_size: usize = initial_consumer_count * producer_count * 1000;
    
                let portion_queue: Arc<dyn MpmcPortionQueue<Grille>> = Arc::new(BlownQueue::create_concurrent_bounded_blown_queue(max_queue_size));
                Box::new(TurningGrilleCrackerProducerConsumer::new(initial_consumer_count, producer_count, portion_queue))
            }
            "concurrent_unbounded" =>
            {
                let initial_consumer_count: usize = cpu_count * 3;
                let producer_count: usize = cpu_count;
                let max_queue_size: usize = initial_consumer_count * producer_count * 1000;
    
                let portion_queue: Arc<dyn MpmcPortionQueue<Grille>> = Arc::new(BlownQueue::create_concurrent_unbounded_blown_queue(max_queue_size));
                Box::new(TurningGrilleCrackerProducerConsumer::new(initial_consumer_count, producer_count, portion_queue))
            }
            "crossbeam_array" =>
            {
                let initial_consumer_count: usize = cpu_count * 3;
                let producer_count: usize = cpu_count;
                let max_queue_size: usize = initial_consumer_count * producer_count * 1000;
    
                let portion_queue: Arc<dyn MpmcPortionQueue<Grille>> = Arc::new(BlownQueue::create_crossbeam_array_blown_queue(max_queue_size));
                Box::new(TurningGrilleCrackerProducerConsumer::new(initial_consumer_count, producer_count, portion_queue))
            }
            "crossbeam_seg" =>
            {
                let initial_consumer_count: usize = cpu_count * 3;
                let producer_count: usize = cpu_count;
                let max_queue_size: usize = initial_consumer_count * producer_count * 1000;
    
                let portion_queue: Arc<dyn MpmcPortionQueue<Grille>> = Arc::new(BlownQueue::create_crossbeam_seg_blown_queue(max_queue_size));
                Box::new(TurningGrilleCrackerProducerConsumer::new(initial_consumer_count, producer_count, portion_queue))
            }
            "async_mpmc" =>
            {
                let initial_consumer_count: usize = cpu_count * 3;
                let producer_count: usize = cpu_count;
                let max_queue_size: usize = initial_consumer_count * producer_count * 1000;
    
                let portion_queue: Arc<dyn MpmcPortionQueue<Grille>> = Arc::new(BlownQueue::create_async_mpmc_channel_blown_queue(max_queue_size));
                Box::new(TurningGrilleCrackerProducerConsumer::new(initial_consumer_count, producer_count, portion_queue))
            }
            "textbook" =>
            {
                let initial_consumer_count: usize = cpu_count * 3;
                let producer_count: usize = cpu_count;
                let max_queue_size: usize = initial_consumer_count * producer_count * 1000;
    
                let portion_queue: Arc<dyn MpmcPortionQueue<Grille>> = Arc::new(StdTextbookPortionQueue::new(max_queue_size));
                Box::new(TurningGrilleCrackerProducerConsumer::new(initial_consumer_count, producer_count, portion_queue))
            }
            "textbook_pl" =>
            {
                let initial_consumer_count: usize = cpu_count * 3;
                let producer_count: usize = cpu_count;
                let max_queue_size: usize = initial_consumer_count * producer_count * 1000;
    
                let portion_queue: Arc<dyn MpmcPortionQueue<Grille>> = Arc::new(ParkingLotTextbookPortionQueue::new(max_queue_size));
                Box::new(TurningGrilleCrackerProducerConsumer::new(initial_consumer_count, producer_count, portion_queue))
            }
            "sync_mpmc" =>
            {
                let initial_consumer_count: usize = cpu_count * 3;
                let producer_count: usize = cpu_count;
                let max_queue_size: usize = initial_consumer_count * producer_count * 1000;
    
                let portion_queue: Arc<dyn MpmcPortionQueue<Grille>> = Arc::new(SyncMpmcPortionQueue::new(max_queue_size));
                Box::new(TurningGrilleCrackerProducerConsumer::new(initial_consumer_count, producer_count, portion_queue))
            }
            "syncless" =>
            {
                Box::new(TurningGrilleCrackerSyncless::new())
            }
            "serial" =>
            {
                Box::new(TurningGrilleCrackerSerial::new())
            }
            _ =>
            {
                panic!("Unexpected argument: {}", arg);
            }
        };
    
    let cracker: Arc<TurningGrilleCracker> = Arc::new(TurningGrilleCracker::new(&cipher_text, min_detected_word_count, cracker_impl_details));
    if !*VERBOSE
    {
        heat_cpu();
    }
    let candidates: BTreeSet<String> = cracker.brute_force();
    
    if !candidates.contains(&clear_text)
    {
        panic!("The correct clear text was not found among the decrypted candidates.");
    }
}
