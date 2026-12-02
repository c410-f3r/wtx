use crate::collections::DequeUsize;
use core::hint::black_box;

const N: Len = 4096;

type Instance = DequeUsize<Len>;
type Len = usize;

#[bench]
fn get(bencher: &mut test::Bencher) {
  let deque = wrapping_instance();
  bencher.iter(|| {
    for idx in 0..N {
      let _ = black_box(deque.get(idx));
    }
  });
}

#[bench]
fn push_front_and_then_pop_back(bencher: &mut test::Bencher) {
  let mut deque = Instance::with_capacity(N).unwrap();
  bencher.iter(|| {
    for elem in 0..N {
      deque.push_front(black_box(elem)).unwrap();
    }
    for _ in 0..N {
      let _ = black_box(deque.pop_back());
    }
  });
}

#[bench]
fn push_back_and_then_pop_front(bencher: &mut test::Bencher) {
  let mut deque = Instance::with_capacity(N).unwrap();
  bencher.iter(|| {
    for elem in 0..N {
      deque.push_back(black_box(elem)).unwrap();
    }
    for _ in 0..N {
      let _ = black_box(deque.pop_front());
    }
  });
}

fn wrapping_instance() -> Instance {
  let mut deque = Instance::with_capacity(N).unwrap();
  for elem in 0..N / 2 {
    deque.push_front(elem).unwrap();
  }
  for elem in 0..N / 2 {
    deque.push_back(elem).unwrap();
  }
  deque
}
