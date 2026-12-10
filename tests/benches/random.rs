use generic_ec::{curves, Curve, Scalar};
use rand::RngCore;

criterion::criterion_main!(benches);
criterion::criterion_group!(benches, random);

fn random(c: &mut criterion::Criterion) {
    let mut rng = rand_dev::DevRng::new();

    print_prng_bytes_read(&mut rng);

    random_for_curve::<curves::Secp256k1>(c, &mut rng, "secp256k1");
    random_for_curve::<curves::Secp256r1>(c, &mut rng, "secp256r1");
    random_for_curve::<curves::Secp384r1>(c, &mut rng, "secp384r1");
    random_for_curve::<curves::Secp521r1>(c, &mut rng, "secp521r1");
    random_for_curve::<curves::Stark>(c, &mut rng, "stark");
    random_for_curve::<curves::Ed25519>(c, &mut rng, "ed25519");
}

fn random_for_curve<E: Curve>(
    c: &mut criterion::Criterion,
    rng: &mut impl RngCore,
    curve_name: &str,
) {
    let mut g = c.benchmark_group(format!("random/{curve_name}"));
    g.bench_function("const-time", |b| b.iter(|| Scalar::<E>::random(rng)));
    g.bench_function("vartime", |b| b.iter(|| Scalar::<E>::random_vartime(rng)));
}

/// Measures and prints the average amount of bytes read from PRNG per generated scalar
///
/// Unlike timings, this metric is deterministic for a given PRNG seed and doesn't depend
/// on the machine, so it's useful to spot an inefficient rejection sampling
fn print_prng_bytes_read(rng: &mut impl RngCore) {
    const N: u64 = 10_000;

    let mut table = tabled::builder::Builder::new();
    table.push_record(["curve", "const-time", "vartime"]);

    measure_prng_bytes_read::<curves::Secp256k1>(&mut table, rng, "secp256k1", N);
    measure_prng_bytes_read::<curves::Secp256r1>(&mut table, rng, "secp256r1", N);
    measure_prng_bytes_read::<curves::Secp384r1>(&mut table, rng, "secp384r1", N);
    measure_prng_bytes_read::<curves::Secp521r1>(&mut table, rng, "secp521r1", N);
    measure_prng_bytes_read::<curves::Stark>(&mut table, rng, "stark", N);
    measure_prng_bytes_read::<curves::Ed25519>(&mut table, rng, "ed25519", N);

    println!("Average amount of bytes read from PRNG per scalar (over {N} samples)");
    println!(
        "{}\n",
        table
            .build()
            .with(tabled::settings::style::Style::markdown())
    );
}

fn measure_prng_bytes_read<E: Curve>(
    table: &mut tabled::builder::Builder,
    rng: &mut impl RngCore,
    curve_name: &str,
    n: u64,
) {
    let mut rng = generic_ec_tests::CountingRng::new(rng);

    for _ in 0..n {
        let _ = Scalar::<E>::random(&mut rng);
    }
    let const_time = rng.bytes_read as f64 / n as f64;

    rng.reset();
    for _ in 0..n {
        let _ = Scalar::<E>::random_vartime(&mut rng);
    }
    let vartime = rng.bytes_read as f64 / n as f64;

    table.push_record([
        curve_name.to_string(),
        format!("{const_time:.1}"),
        format!("{vartime:.1}"),
    ]);
}
