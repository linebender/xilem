<div align="center">

# Xilem Testing

**Headless Test Harness for Xilem**

[![Latest published version.](https://img.shields.io/crates/v/xilem_testing.svg)](https://crates.io/crates/xilem_testing)
[![Documentation build status.](https://img.shields.io/docsrs/xilem_testing.svg)](https://docs.rs/xilem_testing)
[![Apache 2.0 license.](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](#license)
\
[![Linebender Zulip chat.](https://img.shields.io/badge/Linebender-%23xilem-blue?logo=Zulip)](https://xi.zulipchat.com/#narrow/channel/317477-xilem)
[![GitHub Actions CI status.](https://img.shields.io/github/actions/workflow/status/linebender/xilem/ci.yml?logo=github&label=CI)](https://github.com/linebender/xilem/actions)
[![Dependency staleness status.](https://deps.rs/crate/xilem_testing/latest/status.svg)](https://deps.rs/crate/xilem_testing)

</div>

<!-- We use cargo-rdme to update the README with the contents of lib.rs.
To edit the following section, update it in lib.rs, then run:
cargo rdme --workspace-project=xilem_testing
Full documentation at https://github.com/orium/cargo-rdme -->

<!-- Intra-doc links used in lib.rs should be evaluated here.
See https://linebender.org/blog/doc-include/ for related discussion. -->

[`XilemHarness`]: https://docs.rs/xilem_testing/latest/xilem_testing/struct.XilemHarness.html

<!-- markdownlint-disable MD053 -->
<!-- cargo-rdme start -->

Headless runner for testing [Xilem](https://docs.rs/xilem/latest/) applications.

See [`XilemHarness`] for details.

<!-- cargo-rdme end -->
<!-- markdownlint-enable MD053 -->

## Minimum supported Rust Version (MSRV)

This version of Xilem Testing has been verified to compile with **Rust 1.96** and later.

Future versions of Xilem Testing might increase the Rust version requirement.
It will not be treated as a breaking change and as such can even happen with small patch releases.

## Community

Discussion of Xilem Testing development happens in the [Linebender Zulip](https://xi.zulipchat.com/), specifically the [#xilem channel](https://xi.zulipchat.com/#narrow/channel/317477-xilem).
All public content can be read without logging in.

Contributions are welcome by pull request.
The [Rust code of conduct] applies.

## License

Licensed under the Apache License, Version 2.0 ([LICENSE](LICENSE) or <http://www.apache.org/licenses/LICENSE-2.0>)

[Rust code of conduct]: https://www.rust-lang.org/policies/code-of-conduct
