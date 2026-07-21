
#![deny(missing_docs)]
#![warn(rust_2018_idioms)]

use crossbeam_channel as mpsc;
use parking_lot_core::SpinWait;

use std::cell::UnsafeCell;
use std::fmt;
use std::marker::PhantomData;
use std::ops::Deref;
use std::ptr;
use std::sync::atomic;
use std::sync::mpsc as std_mpsc;
use std::sync::Arc;
use std::thread;
use std::time;

const SPINTIME: u32 = 100_000; 

struct SeatState<T> {
    max: usize,
    val: Option<T>,
}

struct MutSeatState<T>(UnsafeCell<SeatState<T>>);
unsafe impl<T> Sync for MutSeatState<T> {}
impl<T> Deref for MutSeatState<T> {
    type Target = UnsafeCell<SeatState<T>>;
    fn deref(&self) -> &Self::Target { panic!("STUB: not implemented") }
}

impl<T> fmt::Debug for MutSeatState<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

struct Seat<T> {
    read: atomic::AtomicUsize,
    state: MutSeatState<T>,

    waiting: AtomicOption<thread::Thread>,
}

impl<T> fmt::Debug for Seat<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T: Clone + Sync> Seat<T> {
    
    fn take(&self) -> T { panic!("STUB: not implemented") }
}

impl<T> Default for Seat<T> {
    fn default() -> Self { panic!("STUB: not implemented") }
}

struct BusInner<T> {
    ring: Vec<Seat<T>>,
    len: usize,
    tail: atomic::AtomicUsize,
    closed: atomic::AtomicBool,
}

impl<T> fmt::Debug for BusInner<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

pub struct Bus<T> {
    state: Arc<BusInner<T>>,

    readers: usize,

    rleft: Vec<usize>,

    leaving: (mpsc::Sender<usize>, mpsc::Receiver<usize>),

    #[allow(clippy::type_complexity)]
    waiting: (
        mpsc::Sender<(thread::Thread, usize)>,
        mpsc::Receiver<(thread::Thread, usize)>,
    ),

    unpark: mpsc::Sender<thread::Thread>,

    cache: Vec<(thread::Thread, usize)>,
}

impl<T> fmt::Debug for Bus<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T> Bus<T> {
    
    pub fn new(mut len: usize) -> Bus<T> { panic!("STUB: not implemented") }

    #[inline]
    fn expected(&mut self, at: usize) -> usize { panic!("STUB: not implemented") }

    fn broadcast_inner(&mut self, val: T, block: bool) -> Result<(), T> { panic!("STUB: not implemented") }

    pub fn try_broadcast(&mut self, val: T) -> Result<(), T> { panic!("STUB: not implemented") }

    pub fn broadcast(&mut self, val: T) { panic!("STUB: not implemented") }

    pub fn add_rx(&mut self) -> BusReader<T> { panic!("STUB: not implemented") }

    pub fn rx_count(&self) -> usize { panic!("STUB: not implemented") }
}

impl<T> Drop for Bus<T> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

#[derive(Clone, Copy)]
enum RecvCondition {
    Try,
    Block,
    Timeout(time::Duration),
}

pub struct BusReader<T> {
    bus: Arc<BusInner<T>>,
    head: usize,
    leaving: mpsc::Sender<usize>,
    waiting: mpsc::Sender<(thread::Thread, usize)>,
    closed: bool,
}

impl<T> fmt::Debug for BusReader<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T: Clone + Sync> BusReader<T> {
    
    fn recv_inner(&mut self, block: RecvCondition) -> Result<T, std_mpsc::RecvTimeoutError> { panic!("STUB: not implemented") }

    pub fn try_recv(&mut self) -> Result<T, std_mpsc::TryRecvError> { panic!("STUB: not implemented") }

    pub fn recv(&mut self) -> Result<T, std_mpsc::RecvError> { panic!("STUB: not implemented") }

    pub fn recv_timeout(
        &mut self,
        timeout: time::Duration,
    ) -> Result<T, std_mpsc::RecvTimeoutError> { panic!("STUB: not implemented") }
}

impl<T> BusReader<T> {
    
    pub fn iter(&mut self) -> BusIter<'_, T> { panic!("STUB: not implemented") }
}

impl<T> Drop for BusReader<T> {
    #[allow(unused_must_use)]
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

pub struct BusIter<'a, T>(&'a mut BusReader<T>);

pub struct BusIntoIter<T>(BusReader<T>);

impl<'a, T: Clone + Sync> IntoIterator for &'a mut BusReader<T> {
    type Item = T;
    type IntoIter = BusIter<'a, T>;
    fn into_iter(self) -> BusIter<'a, T> { panic!("STUB: not implemented") }
}

impl<T: Clone + Sync> IntoIterator for BusReader<T> {
    type Item = T;
    type IntoIter = BusIntoIter<T>;
    fn into_iter(self) -> BusIntoIter<T> { panic!("STUB: not implemented") }
}

impl<'a, T: Clone + Sync> Iterator for BusIter<'a, T> {
    type Item = T;
    fn next(&mut self) -> Option<T> { panic!("STUB: not implemented") }
}

impl<T: Clone + Sync> Iterator for BusIntoIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> { panic!("STUB: not implemented") }
}

struct AtomicOption<T> {
    ptr: atomic::AtomicPtr<T>,
    _marker: PhantomData<Option<Box<T>>>,
}

impl<T> fmt::Debug for AtomicOption<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { panic!("STUB: not implemented") }
}

unsafe impl<T: Send> Send for AtomicOption<T> {}
unsafe impl<T: Send> Sync for AtomicOption<T> {}

impl<T> AtomicOption<T> {
    fn empty() -> Self { panic!("STUB: not implemented") }

    fn swap(&self, val: Option<Box<T>>) -> Option<Box<T>> { panic!("STUB: not implemented") }

    fn take(&self) -> Option<Box<T>> { panic!("STUB: not implemented") }
}

impl<T> Drop for AtomicOption<T> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}
