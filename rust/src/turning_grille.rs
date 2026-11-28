mod words_trie;
mod grille;

pub use grille::Grille;
use grille::GrilleInterval;
use words_trie::WordsTrie;
use super::VERBOSE;
use blown_queue::MpmcPortionQueue;

use std::vec::Vec;
use std::collections::BTreeSet;
use std::clone::Clone;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::AtomicIsize;
use std::sync::atomic::Ordering;
use std::sync::Mutex;
use std::sync::Arc;
use std::thread;
use std::thread::JoinHandle;
use std::thread::available_parallelism;
use std::time::Instant;
use std::time::Duration;
use std::string::String;
use std::sync::LazyLock;
use regex::Regex;
use concurrent_queue::ConcurrentQueue;


pub static NOT_CAPITAL_ENGLISH_LETTERS_RE: LazyLock<Regex> = LazyLock::new(||
    {
        Regex::new(r"[^A-Z]").unwrap()
    });


#[derive(Clone)]
pub struct TurningGrilleCrackerMilestoneState
{
    start: Instant,
    milestone_start: Instant,
    grille_count_at_milestone_start: u64,
    best_grilles_per_second: u64
}

impl TurningGrilleCrackerMilestoneState
{
    pub fn new() -> Self
    {
        Self
        {
            start: Instant::now(),
            milestone_start: Instant::now(),
            grille_count_at_milestone_start: 0,
            best_grilles_per_second: 0
        }
    }
}

pub trait TurningGrilleCrackerImplDetails : Send + Sync
{
    fn modify_cracker_milestone_state(self: Arc<Self>, cracker: &Arc<TurningGrilleCracker>,
        accessor: fn(cracker: &Arc<TurningGrilleCracker>, cracker_milestone_state: &mut TurningGrilleCrackerMilestoneState));
    fn clone_cracker_milestone_state(self: Arc<Self>) -> TurningGrilleCrackerMilestoneState;
        
    fn brute_force(self: Arc<Self>, cracker: &Arc<TurningGrilleCracker>);
    
    fn try_milestone(self: Arc<Self>, cracker: &Arc<TurningGrilleCracker>, milestone_end: Instant, grille_count_so_far: u64);
                
    fn milestones_summary(self: Arc<Self>, _cracker: &Arc<TurningGrilleCracker>) -> String
    {
        String::from("")
    }
}

pub struct TurningGrilleCracker
{
    verbose: bool,
    
    side_length: usize,
    grille_count: u64,
    grille_count_so_far: AtomicU64,

    cipher_text: Vec<char>,
    min_detected_word_count: usize,
    words_trie: Arc<WordsTrie>,
    candidates: Mutex<Option<BTreeSet<String>>>,
    
    impl_details: Arc<dyn TurningGrilleCrackerImplDetails>
}

impl TurningGrilleCracker
{
    const WORDS_FILE_PATH: &'static str = "3000words.txt";
    
    
    pub fn new(cipher_text: &str, min_detected_word_count: usize, impl_details: Box<dyn TurningGrilleCrackerImplDetails>) -> Self
    {
        let cipher_text: String = cipher_text.to_uppercase();
        if NOT_CAPITAL_ENGLISH_LETTERS_RE.is_match(&cipher_text)
        {
            panic!("The ciphertext must contain only English letters.");
        }
        let cipher_text: Vec<char> = cipher_text.chars().collect();
        
        let side_length: usize = (cipher_text.len() as f32).sqrt() as usize;
        if side_length == 0  ||  side_length % 2 != 0  ||  side_length * side_length != cipher_text.len()
        {
            panic!("The ciphertext length must be a square of a positive odd number.");
        }
        
        let mut grille_count: u64 = 1;
        for _i in 0..(side_length * side_length / 4)
        {
            grille_count *= 4;
        }
        
        Self
        {
            verbose: *VERBOSE,
            side_length: side_length,
            grille_count: grille_count,
            grille_count_so_far: AtomicU64::new(0),
            cipher_text: cipher_text,
            min_detected_word_count: min_detected_word_count,
            words_trie: Arc::new(WordsTrie::new(TurningGrilleCracker::WORDS_FILE_PATH)),
            candidates: Mutex::new(None),
            impl_details: Arc::from(impl_details)
        }
    }
    
    pub fn brute_force(self: &Arc<Self>) -> BTreeSet<String>
    {
        self.candidates.lock().unwrap().replace(BTreeSet::new());
        self.impl_details.clone().modify_cracker_milestone_state(self,
            | _, milestone_state: &mut TurningGrilleCrackerMilestoneState |
            {
                milestone_state.start = Instant::now();
                milestone_state.milestone_start = milestone_state.start;
            });
            
        self.impl_details.clone().brute_force(self);
        
        let end: Instant = Instant::now();
        let milestone_state: TurningGrilleCrackerMilestoneState = self.impl_details.clone().clone_cracker_milestone_state();
        let elapsed_time_ns: u128 = end.duration_since(milestone_state.start).as_nanos();
        let grills_per_second: u64 = ((self.grille_count as u128 * Duration::from_secs(1).as_nanos()) / elapsed_time_ns) as u64;
        
        eprint!("Average speed: {} grilles/s; best speed: {} grilles/s", grills_per_second, milestone_state.best_grilles_per_second);
        let summary: String = self.impl_details.clone().milestones_summary(self);
        if !summary.is_empty()
        {
            eprint!("; {}", summary);
        }
        eprintln!();
        
        if self.grille_count_so_far.load(Ordering::Acquire) != self.grille_count
        {
            panic!("Some grilles got lost.");
        }
        
        self.candidates.lock().unwrap().take().unwrap()
    }
    
    fn apply_grille(self: &Arc<Self>, grille: &Grille) -> u64
    {
        let cipher_text_length: usize = self.cipher_text.len();
        let mut candidate_buf: String = String::with_capacity(cipher_text_length);
        
        for rotation in 0..4
        {
            for y in 0..self.side_length
            {
                for x in 0..self.side_length
                {
                    if grille.is_hole(x, y, rotation)
                    {
                        candidate_buf.push(self.cipher_text[y * self.side_length + x]);
                    }
                }
            }
        }
        
        self.find_words_and_report(&candidate_buf);
        let mut candidate_rev_buf: String = String::with_capacity(cipher_text_length);
        // The following loop may be replaced by: candidate_buf.chars().rev().collect_into(&mut candidate_rev_buf);
        for c in candidate_buf.chars().rev()
        {
            candidate_rev_buf.push(c);
        }
        self.find_words_and_report(&candidate_rev_buf);
        
        self.grille_count_so_far.fetch_add(1, Ordering::Release) + 1
    }

    fn register_one_applied_grill(self: &Arc<Self>, grille_count_so_far:u64)
    {
        if grille_count_so_far % (self.grille_count / 1000) == 0   // A milestone every 0.1%.
        {
            let milestone_end: Instant = Instant::now();
            self.impl_details.clone().try_milestone(self, milestone_end, grille_count_so_far);
        }
    }

    fn milestone(self: &Arc<TurningGrilleCracker>, milestone_end: Instant, grille_count_so_far: u64, milestone_state: &mut TurningGrilleCrackerMilestoneState, milestone_details_status: String)
        -> Option<u64>
    {
        let elapsed_time: Duration = milestone_end.duration_since(milestone_state.milestone_start);
        let elapsed_time_ns:u128 = elapsed_time.as_nanos();
        if elapsed_time_ns > 0  &&  grille_count_so_far >= milestone_state.grille_count_at_milestone_start
        {
            let grille_count_for_milestone: u64 = grille_count_so_far - milestone_state.grille_count_at_milestone_start;
            let grilles_per_second: u64 = (grille_count_for_milestone as u128 * Duration::from_secs(1).as_nanos() / elapsed_time_ns) as u64;
            if grilles_per_second > milestone_state.best_grilles_per_second
            {
                milestone_state.best_grilles_per_second = grilles_per_second;
            }
            
            if self.verbose
            {
                let done: f32 = grille_count_so_far as f32 * 100.0 / self.grille_count as f32;

                eprint!("{:.1}% done; ", done);
                eprint!("current speed: {} grilles/s; ", grilles_per_second);
                eprint!("best speed so far: {} grilles/s", milestone_state.best_grilles_per_second);
                if !milestone_details_status.is_empty()
                {
                    eprint!("; {}", milestone_details_status);
                }
                eprintln!();
            }
            
            milestone_state.milestone_start = milestone_end;
            milestone_state.grille_count_at_milestone_start = grille_count_so_far;
            
            Some(grilles_per_second)
        }
        else
        {
            None
        }
    }
    
    fn find_words_and_report(&self, candidate: &str)
    {
        let words_found: usize = self.words_trie.count_words(candidate);
        if words_found >= self.min_detected_word_count
        {
            self.candidates.lock().unwrap().as_mut().unwrap().insert(candidate.to_string());
            if self.verbose
            {
                println!("{}: {}", words_found, candidate);
            }
        }        
    }
}



struct ProducerConsumerMilestoneState
{
    improving: isize,
    adding_threads: bool,
    prev_grilles_per_second: u64,
    best_consumer_count: usize,
    best_grilles_per_second: u64,
    cracker_milestone_state: TurningGrilleCrackerMilestoneState
}

impl ProducerConsumerMilestoneState
{
    pub fn new() -> Self
    {
        Self
        {
            improving: 0,
            adding_threads: true,
            prev_grilles_per_second: 0,
            best_consumer_count: 0,
            best_grilles_per_second: 0,
            cracker_milestone_state: TurningGrilleCrackerMilestoneState::new()
        }
    }
}

pub struct TurningGrilleCrackerProducerConsumer
{
    initial_consumer_count: usize,
    producer_count: usize,
    portion_queue: Arc<dyn MpmcPortionQueue<Grille>>,

    consumer_count: AtomicIsize,         // This may get negative for a short while, so don't make it unsigned.
    consumer_threads: ConcurrentQueue<JoinHandle<()>>,
    shutdown_n_consumers: AtomicIsize,     // This may get negative for a short while, so don't make it unsigned.
    milestone_state_mutex: Mutex<ProducerConsumerMilestoneState>
}

impl TurningGrilleCrackerImplDetails for TurningGrilleCrackerProducerConsumer
{
    fn modify_cracker_milestone_state(self: Arc<Self>, cracker: &Arc<TurningGrilleCracker>,
            accessor: fn(cracker: &Arc<TurningGrilleCracker>, cracker_milestone_state: &mut TurningGrilleCrackerMilestoneState))
    {
        let mut milestone_lock = self.milestone_state_mutex.lock().unwrap();
        accessor(cracker, &mut milestone_lock.cracker_milestone_state);
    }
    
    fn clone_cracker_milestone_state(self: Arc<Self>) -> TurningGrilleCrackerMilestoneState
    {
        let milestone_lock = self.milestone_state_mutex.lock().unwrap();
        milestone_lock.cracker_milestone_state.clone()
    }
    
    fn brute_force(self: Arc<Self>, cracker: &Arc<TurningGrilleCracker>)
    {
        let producer_threads: Vec<JoinHandle<()>> = self.start_producer_threads(cracker);
        self.start_initial_consumer_threads(cracker);
        
        for producer_thread in &mut producer_threads.into_iter()
        {
            let _ = producer_thread.join().unwrap();
        }
        
        self.portion_queue.stop_consumers();

        loop
        {
            match self.consumer_threads.pop()
            {
                Ok(consumer_thread) =>
                {
                    let _ = consumer_thread.join().unwrap();
                }
                Err(_) =>
                {
                    break;
                }
            }
        }
    }
    
    fn try_milestone(self: Arc<Self>, cracker: &Arc<TurningGrilleCracker>, milestone_end: Instant, grille_count_so_far: u64)
    {
        let milestone_try_lock = self.milestone_state_mutex.try_lock();
        if milestone_try_lock.is_ok()
        {
            let mut milestone_state = milestone_try_lock.unwrap();
            
            let queue_size: usize = self.portion_queue.get_size();
            
            let mut milestone_status: String = String::new();
            if cracker.verbose
            {
                milestone_status.push_str("consumers: ");
                milestone_status.push_str(self.consumer_count.load(Ordering::Relaxed).to_string().as_str());
                milestone_status.push_str("; queue size: ");
                milestone_status.push_str(queue_size.to_string().as_str());
                milestone_status.push_str("/");
                milestone_status.push_str(self.portion_queue.get_max_size().to_string().as_str());
            }
            
            let grilles_per_second: Option<u64> =
                cracker.milestone(milestone_end, grille_count_so_far, &mut milestone_state.cracker_milestone_state, milestone_status);
            let grilles_per_second: u64 =
                match grilles_per_second
                {
                    None =>
                    {
                        return;
                    }
                    Some(grilles_per_second) =>
                    {
                        grilles_per_second
                    }
                };
            
            if grilles_per_second > milestone_state.best_grilles_per_second
            {
                milestone_state.best_grilles_per_second = grilles_per_second;
                milestone_state.best_consumer_count = self.consumer_count.load(Ordering::Relaxed) as usize;
            }
            
            if grille_count_so_far < cracker.grille_count
            {
                if grilles_per_second < milestone_state.prev_grilles_per_second
                {
                    milestone_state.improving -= 1;
                }
                else if grilles_per_second > milestone_state.prev_grilles_per_second
                {
                    milestone_state.improving += 1;
                }
    
                if milestone_state.improving >= 1 || milestone_state.improving <= -2
                {
                    if milestone_state.improving < 0
                    {
                        milestone_state.adding_threads = !milestone_state.adding_threads;
                    }
                    milestone_state.improving = 0;
    
                    if milestone_state.adding_threads
                    {
                        let _ = self.consumer_threads.push(self.start_consumer_thread(cracker));
                    }
                    else
                    {
                        self.shutdown_n_consumers.fetch_add(1, Ordering::Release);
                    }
                }
    
                milestone_state.prev_grilles_per_second = grilles_per_second;
            }
        }
    }
    
    fn milestones_summary(self: Arc<Self>, _cracker: &Arc<TurningGrilleCracker>) -> String
    {
        let milestone_state = self.milestone_state_mutex.lock().unwrap();
        let mut ret: String = String::from("best consumer count: ");
        ret.push_str(milestone_state.best_consumer_count.to_string().as_str());
        ret
    }
}

impl TurningGrilleCrackerProducerConsumer
{
    pub fn new(initial_consumer_count: usize, producer_count: usize, portion_queue: Arc<dyn MpmcPortionQueue<Grille>>) -> Self
    {
        Self
        {
            initial_consumer_count: initial_consumer_count,
            producer_count: producer_count,
            portion_queue: portion_queue,

            consumer_count: AtomicIsize::new(0),
            consumer_threads: ConcurrentQueue::<JoinHandle<()>>::unbounded(),
            shutdown_n_consumers: AtomicIsize::new(0),
            
            milestone_state_mutex: Mutex::new(ProducerConsumerMilestoneState::new())
        }
    }
    
    fn start_producer_threads(self: &Arc<Self>, cracker: &Arc<TurningGrilleCracker>) -> Vec<JoinHandle<()>>
    {
        let mut producer_threads: Vec<JoinHandle<()>> = Vec::with_capacity(self.producer_count);
        
        let mut next_interval_begin: u64 = 0;
        let interval_length: u64 = (cracker.grille_count as f64 / self.producer_count as f64).ceil() as u64;
        for i in 0..self.producer_count
        {
            let portion_queue: Arc<dyn MpmcPortionQueue<Grille>> = self.portion_queue.clone();
            let mut grille_interval: GrilleInterval = GrilleInterval::new(cracker.side_length / 2, next_interval_begin,
                if i < self.producer_count - 1 { next_interval_begin + interval_length } else { cracker.grille_count });
                
            producer_threads.push(thread::spawn(move ||
                {
                    loop
                    {
                        let grille: Option<Grille> = grille_interval.clone_next();
                        match grille
                        {
                            None =>
                            {
                                break;    
                            }
                            Some(grille) =>
                            {
                                portion_queue.add_portion(grille);
                            }
                        };
                    }
                }));
                
            next_interval_begin += interval_length;
        }
        
        producer_threads
    }
    
    fn start_initial_consumer_threads(self: &Arc<Self>, cracker: &Arc<TurningGrilleCracker>)
    {
        for _i in 0..self.initial_consumer_count
        {
            let _ = self.consumer_threads.push(self.start_consumer_thread(cracker));
        }
    }
    
    fn start_consumer_thread(self: &Arc<Self>, cracker: &Arc<TurningGrilleCracker>) -> JoinHandle<()>
    {
        self.consumer_count.fetch_add(1, Ordering::Release);
        
        let portion_queue: Arc<dyn MpmcPortionQueue<Grille>> = self.portion_queue.clone();
        let cracker: Arc<TurningGrilleCracker> = cracker.clone();
        let self_: Arc<Self> = self.clone();
        thread::spawn(move ||
            {
                loop
                {
                    let grille: Option<Grille> = portion_queue.retrieve_portion();
                    let grille_count_so_far:u64 = match grille
                    {
                        None =>
                        {
                            self_.consumer_count.fetch_sub(1, Ordering::Release);
                            break;    
                        }
                        Some(grille) =>
                        {
                            cracker.apply_grille(&grille)
                        }
                    };
                    cracker.register_one_applied_grill(grille_count_so_far);
                    
                    if self_.shutdown_n_consumers.load(Ordering::Relaxed) > 0
                    {
                        if self_.shutdown_n_consumers.fetch_sub(1, Ordering::AcqRel) > 0
                        {
                            if self_.consumer_count.fetch_sub(1, Ordering::AcqRel) > 1   // There should be at least one consumer running.
                            {
                                break;
                            }
                            else
                            {
                                self_.consumer_count.fetch_add(1, Ordering::Release);
                            }
                        }
                        else
                        {
                            self_.shutdown_n_consumers.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                }
            })
    }
}



struct SynclessMilestoneState
{
    grille_intervals_completion: Vec<(Arc<AtomicU64>, u64)>,
    cracker_milestone_state: TurningGrilleCrackerMilestoneState
}

impl SynclessMilestoneState
{
    pub fn new() -> Self
    {
        Self
        {
            grille_intervals_completion: Vec::<(Arc<AtomicU64>, u64)>::new(),
            cracker_milestone_state: TurningGrilleCrackerMilestoneState::new()
        }
    }
}

pub struct TurningGrilleCrackerSyncless
{
    worker_count: AtomicUsize,
    milestone_state_mutex: Mutex<SynclessMilestoneState>
}

impl TurningGrilleCrackerImplDetails for TurningGrilleCrackerSyncless
{
    fn modify_cracker_milestone_state(self: Arc<Self>, cracker: &Arc<TurningGrilleCracker>,
            accessor: fn(cracker: &Arc<TurningGrilleCracker>, cracker_milestone_state: &mut TurningGrilleCrackerMilestoneState))
    {
        let mut milestone_lock = self.milestone_state_mutex.lock().unwrap();
        accessor(cracker, &mut milestone_lock.cracker_milestone_state);
    }

    fn clone_cracker_milestone_state(self: Arc<Self>) -> TurningGrilleCrackerMilestoneState
    {
        let milestone_lock = self.milestone_state_mutex.lock().unwrap();
        milestone_lock.cracker_milestone_state.clone()
    }

    fn brute_force(self: Arc<Self>, cracker: &Arc<TurningGrilleCracker>)
    {
        let cpu_count: usize = available_parallelism().unwrap().get();
        
        let worker_threads: Vec<JoinHandle<()>> = self.start_worker_threads(cracker, cpu_count);

        for worker_thread in &mut worker_threads.into_iter()
        {
            let _ = worker_thread.join().unwrap();
        }
    }
    
    fn try_milestone(self: Arc<Self>, cracker: &Arc<TurningGrilleCracker>, milestone_end: Instant, grille_count_so_far: u64)
    {
        let milestone_try_lock = self.milestone_state_mutex.try_lock();
        if milestone_try_lock.is_ok()
        {
            let mut milestone_state = milestone_try_lock.unwrap();
            
            let mut milestone_status: String = String::new();        
            if cracker.verbose
            {
                milestone_status.push_str("workers: ");
                milestone_status.push_str(self.worker_count.load(Ordering::Relaxed).to_string().as_str());
                milestone_status.push_str("; completion per worker: ");

                let mut first: bool = true;
                for (processed_grills_count, total_grills_count) in &milestone_state.grille_intervals_completion
                {
                    if !first
                    {
                        milestone_status.push_str("/");
                    }
                    else
                    {
                        first = false;
                    }
                    
                    let processed_grills_count: u64 = processed_grills_count.load(Ordering::Relaxed);
                    let completion: f32 = processed_grills_count as f32 * 100.0 / *total_grills_count as f32;
                    milestone_status.push_str(format!("{:.1}", completion).as_str());
                }

                milestone_status.push_str("% done");
            }
            
            cracker.milestone(milestone_end, grille_count_so_far, &mut milestone_state.cracker_milestone_state, milestone_status);
        }
    }
}

impl TurningGrilleCrackerSyncless
{
    pub fn new() -> Self
    {
        Self
        {
            worker_count: AtomicUsize::new(0),
            milestone_state_mutex: Mutex::new(SynclessMilestoneState::new())
        }
    }
    
    fn start_worker_threads(self: &Arc<Self>, cracker: &Arc<TurningGrilleCracker>, initial_worker_count: usize) -> Vec<JoinHandle<()>>
    {
        let mut worker_threads: Vec<JoinHandle<()>> = Vec::with_capacity(initial_worker_count);
        
        let mut milestone_lock = self.milestone_state_mutex.lock().unwrap();
        milestone_lock.grille_intervals_completion.reserve_exact(initial_worker_count);
        
        let mut next_interval_begin: u64 = 0;
        let interval_length: u64 = (cracker.grille_count as f64 / initial_worker_count as f64).ceil() as u64;
        for i in 0..initial_worker_count
        {
            self.worker_count.fetch_add(1, Ordering::Relaxed);
            
            let next_interval_end: u64 = if i < initial_worker_count - 1 { next_interval_begin + interval_length } else { cracker.grille_count };
            let mut grille_interval: GrilleInterval = GrilleInterval::new(cracker.side_length / 2, next_interval_begin, next_interval_end);
            
            let processed_grills_count: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
            milestone_lock.grille_intervals_completion.push((processed_grills_count.clone(), (next_interval_end - next_interval_begin)));
                
            let cracker: Arc<TurningGrilleCracker> = cracker.clone();
            let self_: Arc<Self> = self.clone();
            worker_threads.push(thread::spawn(move ||
                {
                    loop
                    {
                        let grille: Option<&Grille> = grille_interval.get_next();
                        let grille_count_so_far:u64 = match grille
                        {
                            None =>
                            {
                                break;    
                            }
                            Some(grille) =>
                            {
                                cracker.apply_grille(grille)
                            }
                        };
                        cracker.register_one_applied_grill(grille_count_so_far);
                        
                        processed_grills_count.fetch_add(1, Ordering::Relaxed);
                    }
                    self_.worker_count.fetch_sub(1, Ordering::Relaxed);
                }));
                
            next_interval_begin += interval_length;
        }
        
        worker_threads
    }
}



struct SerialMilestoneState
{
    cracker_milestone_state: TurningGrilleCrackerMilestoneState
}

impl SerialMilestoneState
{
    pub fn new() -> Self
    {
        Self
        {
            cracker_milestone_state: TurningGrilleCrackerMilestoneState::new()
        }
    }
}

pub struct TurningGrilleCrackerSerial
{
    milestone_state_mutex: Mutex<SerialMilestoneState>
}

impl TurningGrilleCrackerImplDetails for TurningGrilleCrackerSerial
{
    fn modify_cracker_milestone_state(self: Arc<Self>, cracker: &Arc<TurningGrilleCracker>,
            accessor: fn(cracker: &Arc<TurningGrilleCracker>, cracker_milestone_state: &mut TurningGrilleCrackerMilestoneState))
    {
        let mut milestone_lock = self.milestone_state_mutex.lock().unwrap();
        accessor(cracker, &mut milestone_lock.cracker_milestone_state);
    }

    fn clone_cracker_milestone_state(self: Arc<Self>) -> TurningGrilleCrackerMilestoneState
    {
        let milestone_lock = self.milestone_state_mutex.lock().unwrap();
        milestone_lock.cracker_milestone_state.clone()
    }

    fn brute_force(self: Arc<Self>, cracker: &Arc<TurningGrilleCracker>)
    {
        let mut grille_interval: GrilleInterval = GrilleInterval::new(cracker.side_length / 2, 0, cracker.grille_count);
        let mut milestone_start: Instant = Instant::now();
        let mut grille_count_at_milestone_start:u64 = 0;
        let mut best_grilles_per_second: u64 = 0;
        
        loop
        {
            let grille: Option<&Grille> = grille_interval.get_next();
            let grille_count_so_far:u64 = match grille
            {
                None =>
                {
                    break;    
                }
                Some(grille) =>
                {
                    cracker.apply_grille(grille)
                }
            };
            
            if grille_count_so_far % (cracker.grille_count / 1000) == 0   // A milestone every 0.1%.
            {
                let milestone_end: Instant = Instant::now();
                let elapsed_time: Duration = milestone_end.duration_since(milestone_start);
                let elapsed_time_ns:u128 = elapsed_time.as_nanos();
                if elapsed_time_ns > 0
                {
                    let grille_count_for_milestone: u64 = grille_count_so_far - grille_count_at_milestone_start;
                    let grilles_per_second: u64 = (grille_count_for_milestone as u128 * Duration::from_secs(1).as_nanos() / elapsed_time_ns) as u64;
                    if grilles_per_second > best_grilles_per_second
                    {
                        best_grilles_per_second = grilles_per_second;
                    }
                    
                    if cracker.verbose
                    {
                        let done: f32 = grille_count_so_far as f32 * 100.0 / cracker.grille_count as f32;

                        eprint!("{:.1}% done; ", done);
                        eprint!("current speed: {} grilles/s; ", grilles_per_second);
                        eprint!("best speed so far: {} grilles/s", best_grilles_per_second);
                        eprintln!();
                    }
                    
                    milestone_start = milestone_end;
                    grille_count_at_milestone_start = grille_count_so_far;
                }                
            }
        }
        {
            let mut milestone_lock = self.milestone_state_mutex.lock().unwrap();
            milestone_lock.cracker_milestone_state.best_grilles_per_second = best_grilles_per_second;
        }
    }

    fn try_milestone(self: Arc<Self>, cracker: &Arc<TurningGrilleCracker>, milestone_end: Instant, grille_count_so_far: u64)
    {
        let milestone_try_lock = self.milestone_state_mutex.try_lock();
        if milestone_try_lock.is_ok()
        {
            let mut milestone_state = milestone_try_lock.unwrap();
            cracker.milestone(milestone_end, grille_count_so_far, &mut milestone_state.cracker_milestone_state, "".to_string());
        }
    }
}

impl TurningGrilleCrackerSerial
{
    pub fn new() -> Self
    {
        Self
        {
            milestone_state_mutex: Mutex::new(SerialMilestoneState::new())
        }
    }
}
