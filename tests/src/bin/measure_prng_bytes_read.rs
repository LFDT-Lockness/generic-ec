fn main() {
    const N: u64 = 10_000;

    let mut rng = rand_dev::DevRng::new();

    let mut table = tabled::builder::Builder::new();
    table.push_record(["curve", "const-time", "vartime"]);

    for_curve::<generic_ec::curves::Secp256k1>(&mut table, &mut rng, "secp256k1", N);
    for_curve::<generic_ec::curves::Secp256r1>(&mut table, &mut rng, "secp256r1", N);
    for_curve::<generic_ec::curves::Secp384r1>(&mut table, &mut rng, "secp384r1", N);
    for_curve::<generic_ec::curves::Secp521r1>(&mut table, &mut rng, "secp521r1", N);
    for_curve::<generic_ec::curves::Stark>(&mut table, &mut rng, "stark", N);
    for_curve::<generic_ec::curves::Ed25519>(&mut table, &mut rng, "ed25519", N);
    for_curve::<generic_ec::curves::Ed448>(&mut table, &mut rng, "ed448", N);

    println!("Average amount of bytes read from PRNG per scalar (over {N} samples)");
    println!(
        "{}\n",
        table
            .build()
            .with(tabled::settings::style::Style::markdown())
    );
}

fn for_curve<E: generic_ec::Curve>(
    table: &mut tabled::builder::Builder,
    rng: &mut impl rand::RngCore,
    curve_name: &str,
    n: u64,
) {
    let mut rng = generic_ec_tests::CountingRng::new(rng);

    for _ in 0..n {
        let _ = generic_ec::Scalar::<E>::random(&mut rng);
    }
    let const_time = rng.bytes_read as f64 / n as f64;

    rng.reset();
    for _ in 0..n {
        let _ = generic_ec::Scalar::<E>::random_vartime(&mut rng);
    }
    let vartime = rng.bytes_read as f64 / n as f64;

    table.push_record([
        curve_name.to_string(),
        format!("{const_time:.1}"),
        format!("{vartime:.1}"),
    ]);
}
