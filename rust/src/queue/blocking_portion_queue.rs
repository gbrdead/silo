use blown_queue::MpmcPortionQueue;

use std::collections::VecDeque;
use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::sync::mpmc::sync_channel;
use std::sync::mpmc::Sender;
use std::sync::mpmc::Receiver;
use std::thread::sleep;
use std::time::Duration;



struct TextbookPortionQueueUnsync<E>
{
    queue: VecDeque<E>,
    work_done: bool
}


pub struct StdTextbookPortionQueue<E>
{
    max_size: usize,

    mutex: Mutex<TextbookPortionQueueUnsync<E>>,
    not_empty_condition: Condvar,
    not_full_condition: Condvar
}

impl<E> StdTextbookPortionQueue<E>
{
    pub fn new(max_size: usize) -> Self
    {
        Self
        {
            max_size: max_size,
            mutex: Mutex::new(TextbookPortionQueueUnsync
                {
                    queue: VecDeque::with_capacity(max_size),
                    work_done: false
                }),
            not_empty_condition: Condvar::new(),
            not_full_condition: Condvar::new()
        }
    }
}

impl<E: Send + Sync> MpmcPortionQueue<E> for StdTextbookPortionQueue<E>
{
    fn add_portion(&self, portion: E)
    {
        let mut self_unsync = self.mutex.lock().unwrap();
        
        while self_unsync.queue.len() >= self.max_size
        {
            self_unsync = self.not_full_condition.wait(self_unsync).unwrap();
        }
        
        self_unsync.queue.push_back(portion);
        
        self.not_empty_condition.notify_one();
    }
    
    fn retrieve_portion(&self) -> Option<E>
    {
        let mut self_unsync = self.mutex.lock().unwrap();
        
        while self_unsync.queue.is_empty()
        {
            if self_unsync.work_done
            {
                return None;
            }
            self_unsync = self.not_empty_condition.wait(self_unsync).unwrap();
        }
        
        let portion: Option<E> = self_unsync.queue.pop_front();
        
        self.not_full_condition.notify_one();
        
        portion
    }
    
    fn stop_consumers(&self)
    {
        let mut self_unsync = self.mutex.lock().unwrap();

        self_unsync.work_done = true;

        self.not_empty_condition.notify_all();
    }
    
    fn get_size(&self) -> usize
    {
        let self_unsync = self.mutex.lock().unwrap();
        self_unsync.queue.len()
    }
    
    fn get_max_size(&self) -> usize
    {
        self.max_size
    }
}



pub struct ParkingLotTextbookPortionQueue<E>
{
    max_size: usize,

    mutex: parking_lot::Mutex<TextbookPortionQueueUnsync<E>>,
    not_empty_condition: parking_lot::Condvar,
    not_full_condition: parking_lot::Condvar
}

impl<E> ParkingLotTextbookPortionQueue<E>
{
    pub fn new(max_size: usize) -> Self
    {
        Self
        {
            max_size: max_size,
            mutex: parking_lot::Mutex::new(TextbookPortionQueueUnsync
                {
                    queue: VecDeque::with_capacity(max_size),
                    work_done: false
                }),
            not_empty_condition: parking_lot::Condvar::new(),
            not_full_condition: parking_lot::Condvar::new()
        }
    }
}

impl<E: Send + Sync> MpmcPortionQueue<E> for ParkingLotTextbookPortionQueue<E>
{
    fn add_portion(&self, portion: E)
    {
        let mut self_unsync = self.mutex.lock();
        
        while self_unsync.queue.len() >= self.max_size
        {
            self.not_full_condition.wait(&mut self_unsync);
        }
        
        self_unsync.queue.push_back(portion);
        
        self.not_empty_condition.notify_one();
    }
    
    fn retrieve_portion(&self) -> Option<E>
    {
        let mut self_unsync = self.mutex.lock();
        
        while self_unsync.queue.is_empty()
        {
            if self_unsync.work_done
            {
                return None;
            }
            self.not_empty_condition.wait(&mut self_unsync);
        }
        
        let portion: Option<E> = self_unsync.queue.pop_front();
        
        self.not_full_condition.notify_one();
        
        portion
    }
    
    fn stop_consumers(&self)
    {
        let mut self_unsync = self.mutex.lock();

        self_unsync.work_done = true;

        self.not_empty_condition.notify_all();
    }
    
    fn get_size(&self) -> usize
    {
        let self_unsync = self.mutex.lock();
        self_unsync.queue.len()
    }
    
    fn get_max_size(&self) -> usize
    {
        self.max_size
    }
}



pub struct SyncMpmcPortionQueue<E>
{
    active_consumer_count: AtomicUsize,
    work_done: AtomicBool,
    max_size: usize,
    sender: Sender<Option<E>>,
    receiver: Receiver<Option<E>>
}

impl<E> SyncMpmcPortionQueue<E>
{
    pub fn new(max_size: usize) -> Self
    {
        let (sender, receiver): (Sender<Option<E>>, Receiver<Option<E>>) = sync_channel::<Option<E>>(max_size);
        Self
        {
            active_consumer_count: AtomicUsize::new(0),
            work_done: AtomicBool::new(false),
            max_size: max_size,
            sender: sender,
            receiver: receiver
        }
    }
}

impl<E: Send + Sync> MpmcPortionQueue<E> for SyncMpmcPortionQueue<E>
{
    fn add_portion(&self, portion: E)
    {
        let _ = self.sender.send(Some(portion));
    }
    
    fn retrieve_portion(&self) -> Option<E>
    {
        self.active_consumer_count.fetch_add(1, Ordering::Release);
        let portion: Option<E> = match self.work_done.load(Ordering::Acquire)
        {
            false =>
            {
                self.receiver.recv().unwrap()
            }
            true => 
            {
                None
            }
        };
        self.active_consumer_count.fetch_sub(1, Ordering::Release);        
        portion
    }
    
    fn stop_consumers(&self)
    {
        while !self.receiver.is_empty()
        {
            sleep(Duration::from_millis(1));
        }
        self.work_done.store(true, Ordering::Release);
        let active_consumer_count: usize = self.active_consumer_count.load(Ordering::Acquire);
        for _i in 0..active_consumer_count
        {
            let _ = self.sender.send(None);
        }
    }
    
    fn get_size(&self) -> usize
    {
        self.receiver.len()
    }
    
    fn get_max_size(&self) -> usize
    {
        self.max_size
    }
}
