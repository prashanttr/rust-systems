use criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main};
use seqlist::{BackSequence, Queue, Sequence, SinglyLinkedList};
use std::hint::black_box;

fn bench_push_front(c: &mut Criterion) {
    let mut group = c.benchmark_group("push_front");
    for n in [100, 1_000, 10_000] {
        group.bench_with_input(BenchmarkId::new("list", n), &n, |b, &n| {
            b.iter(|| {
                let mut list = SinglyLinkedList::new();
                for i in 0..n {
                    list.push_front(black_box(i));
                }
                list
            })
        });
        group.bench_with_input(BenchmarkId::new("vec", n), &n, |b, &n| {
            b.iter(|| {
                let mut v = Vec::new();
                for i in 0..n {
                    v.push_front(black_box(i));
                }
                v
            })
        });
    }
    group.finish();
}

fn bench_iter(c: &mut Criterion) {
    let mut group = c.benchmark_group("iter");
    for n in [100, 1_000, 10_000] {
        group.bench_with_input(BenchmarkId::new("list", n), &n, |b, &n| {
            let list: SinglyLinkedList<u64> = (0..n).collect();
            b.iter(|| black_box(&list).iter().sum::<u64>())
        });
        group.bench_with_input(BenchmarkId::new("vec", n), &n, |b, &n| {
            let v: Vec<u64> = (0..n).collect();
            b.iter(|| black_box(&v).iter().sum::<u64>())
        });
    }
    group.finish();
}

fn bench_queue_back(c: &mut Criterion) {
    let mut group = c.benchmark_group("queue_back");
    for n in [100, 1_000, 10_000] {
        group.bench_with_input(BenchmarkId::new("push", n), &n, |b, &n| {
            b.iter_batched_ref(
                || (0..n).collect::<Queue<usize>>(),
                |queue| queue.push_back(black_box(n)),
                BatchSize::PerIteration,
            )
        });
        group.bench_with_input(BenchmarkId::new("pop", n), &n, |b, &n| {
            b.iter_batched_ref(
                || (0..n).collect::<Queue<usize>>(),
                |queue| black_box(queue.pop_back()),
                BatchSize::PerIteration,
            )
        });
        group.bench_with_input(BenchmarkId::new("peek", n), &n, |b, &n| {
            let queue: Queue<usize> = (0..n).collect();
            b.iter(|| black_box(black_box(&queue).peek_back().copied()))
        });
        group.bench_with_input(BenchmarkId::new("peek_mut", n), &n, |b, &n| {
            let mut queue: Queue<usize> = (0..n).collect();
            b.iter(|| black_box(black_box(&mut queue).peek_back_mut().copied()))
        });
    }
    group.finish();
}

criterion_group!(benches, bench_push_front, bench_iter, bench_queue_back);
criterion_main!(benches);
