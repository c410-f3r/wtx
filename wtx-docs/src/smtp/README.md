# SMTP

Client implementation of the Simple Mail Transfer Protocol ([RFC 5321](https://datatracker.ietf.org/doc/html/rfc5321)).

To use this functionality, it is necessary to activate the `smtp` feature.

## EHLO

In `no_std` environments EHLO messages are sent with a `[127.0.0.1]` that can be overwritten using the `SmtpClientBuilder::set_helo_name` method. However, in `std` environments the hostname of the running machine will be fetched by default instead.

## Limitations

- No STARTTLS.
- Only PLAIN and LOGIN authentication mechanisms.

## Example

```rust,edition2024,no_run
{{#rustdoc_include ../../../wtx-examples/examples/smtp-client.rs}}
```