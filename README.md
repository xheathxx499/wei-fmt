# wei-fmt

Convert wei to an exact decimal ether string. The formatter uses integer arithmetic, so large balances never pass through a float.

```console
$ cargo run --quiet --bin weifmt -- 1234500000000000000
1.2345
```

Trailing fractional zeros are removed. Non-digit input and values beyond `u128` are reported as errors instead of wrapping.

Run the test suite with `cargo test`.
