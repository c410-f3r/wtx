use crate::collections::DequeUsize;

#[kani::proof]
#[kani::unwind(2)]
fn push_back_pop_back() {
  let elem = kani::any::<u8>();
  let mut queue = DequeUsize::new();
  queue.push_back(elem).unwrap();
  assert!(queue.len() == 1);
  assert!(queue.get(0) == Some(&elem));
  assert!(queue.pop_back() == Some(elem));
  assert!(queue.len() == 0);
}

#[kani::proof]
#[kani::unwind(2)]
fn push_back_pop_front() {
  let elem = kani::any::<u8>();
  let mut queue = DequeUsize::new();
  queue.push_back(elem).unwrap();
  assert!(queue.len() == 1);
  assert!(queue.get(0) == Some(&elem));
  assert!(queue.pop_front() == Some(elem));
  assert!(queue.len() == 0);
}

#[kani::proof]
#[kani::unwind(2)]
fn push_front_pop_back() {
  let elem = kani::any::<u8>();
  let mut queue = DequeUsize::new();
  queue.push_front(elem).unwrap();
  assert!(queue.len() == 1);
  assert!(queue.get(0) == Some(&elem));
  assert!(queue.pop_back() == Some(elem));
  assert!(queue.len() == 0);
}

#[kani::proof]
#[kani::unwind(2)]
fn push_front_pop_front() {
  let elem = kani::any::<u8>();
  let mut queue = DequeUsize::new();
  queue.push_front(elem).unwrap();
  assert!(queue.len() == 1);
  assert!(queue.get(0) == Some(&elem));
  assert!(queue.pop_front() == Some(elem));
  assert!(queue.len() == 0);
}
