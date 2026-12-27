# Dec

Base-10 fixed-point decimal numbers represented by `Dec<T, const N: usize>`, where `T` is the integer storage type and `N` is the number of fractional digits.

Common aliases such as `Ud32_2` or `Id64_9` describe the storage type, signedness and precision.

## Deserialization/Serialization

`Dec` implements `serde::Serialize` and `serde::Deserialize` when one of the following features is enabled.

| Feature         | Wrapper          |
| --------------- | ---------------- |
| `dec-mantissa`  | `DecMantissa`    |
| `dec-num`       | `DecNum`         |
| `dec-str`       | `DecStr`         |

It is also possible to avoid these features and use one of the wrappers directly.

## Conversion between integers

There are `TryFrom` implementations from integers like `i8` or `u128` to `Dec` as well as the other way around.

However, due to the fact that integers represent whole numbers instead of mantissas, `Dec` cannot be converted to a whole number if it contains fractions.

## Example

```rust,edition2024,no_run
{{#rustdoc_include ../../../wtx-examples/examples/dec.rs}}
```
