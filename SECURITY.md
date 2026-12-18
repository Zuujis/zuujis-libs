# Security

These crates run inside Zuujis apps and talk to Zuujis sites. What matters most:

- a way to run code, crash an app or use unbounded memory with a crafted file (a score, a sound, a tag);
- anything that leaks or misuses a member's sign-in, tokens or files;
- a secret committed to this repository.

Please don't put the details in a public issue. Open an issue titled "Security report" with no details, and we will
contact you to receive them privately. We aim to answer within a week.

Everything else is welcome as an ordinary issue.
