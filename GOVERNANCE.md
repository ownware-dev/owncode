# Project Governance

OwnCode is an open-source project maintained under the Ownware organization. This document defines decision-making authority, licensing and contribution rules, release authority, and required GitHub repository protections.

---

## 1. Roles and Decision Making

* **Contributors:** Anyone submitting issues, pull requests, documentation, benchmarks, or bug reports.
* **Reviewers:** Trusted contributors granted triage and code review permissions for specific subsystems defined in [`.github/CODEOWNERS`](.github/CODEOWNERS).
* **Maintainers:** Individuals responsible for architectural integrity, security triage, release signing, and final merge decisions. Current maintainer: `@arthurffht`.

Significant architectural decisions, breaking contract changes, and dependency additions follow consensus review documented as an Architecture Decision Record (ADR) under [`docs/adr/`](docs/adr/).

---

## 2. Licensing and Developer Certificate of Origin (DCO)

OwnCode is dual-licensed under **MIT OR Apache-2.0** (`LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`).

We use the **Developer Certificate of Origin (DCO) 1.1** rather than a Contributor License Agreement (CLA). Every commit in a pull request must include a valid sign-off line (`git commit -s`):

```text
Signed-off-by: Full Name <email@example.com>
```

By adding `Signed-off-by`, the contributor certifies under [DCO 1.1](https://developercertificate.org/) that:

1. The contribution was created in whole or in part by the contributor and the contributor has the right to submit it under the project's `MIT OR Apache-2.0` dual license; or
2. The contribution is based upon previous work covered under an appropriate open-source license and the contributor has the right under that license to submit the modified work under `MIT OR Apache-2.0`; or
3. The contribution was provided directly to the contributor by someone who certified (1) or (2) and has not been modified; and
4. The contributor understands and agrees that the project and the contribution are public and that a record of the contribution (including personal sign-off metadata) is maintained indefinitely.

---

## 3. Security and Release Authority

* **Security Advisories:** Vulnerability triage, severity assessment, and coordinated disclosure are restricted to maintainers under [`SECURITY.md`](SECURITY.md).
* **Releases & Signing:** Tagging releases, promoting channels (`dev`, `alpha`, `beta`, `stable`), and holding release signing authority are restricted to maintainers under [`docs/versioning-and-releases.md`](docs/versioning-and-releases.md) and [ADR-0005](docs/adr/0005-versioning-channels-and-release-governance.md).

---

## 4. Required GitHub Repository Settings and Rulesets

Configure the following rules in GitHub repository settings so repository hygiene and supply-chain protections are enforced mechanically:

### 4.1 `main` Branch Ruleset (Active)
* **Restrict creations / deletions / force pushes:** Block deletion and non-fast-forward updates (`force-push` disabled for everyone).
* **Require a pull request before merging:** Enabled. Require at least 1 approving review once more than one maintainer is active; dismiss stale approvals on new commits; require approval from designated owners in [`.github/CODEOWNERS`](.github/CODEOWNERS).
* **Merge queue / strategy:** Allow **Squash merges only** (preserving clean Conventional Commit subjects on `main` and retaining `Signed-off-by` trailers). Require linear history.
* **Require conversation resolution before merging:** Enabled.
* **Require signed commits:** Recommended for maintainers and release commits.
* **Require status checks to pass before merging:** Require branches to be up to date before merging, requiring:
  * `Rust (ubuntu-latest)`
  * `Rust (windows-latest)`
  * `License & Advisory Audit`
  * `Frontend`

### 4.2 Immutable Release Tag Ruleset (`v*`)
* **Target pattern:** `refs/tags/v*`
* **Restrict updates and deletions:** Enabled (published tags are strictly immutable).
* **Restrict creations:** Restricted to maintainers and protected release workflows.

### 4.3 Repository Health & Features
* **Issue Forms:** Blank issues disabled via [`.github/ISSUE_TEMPLATE/config.yml`](.github/ISSUE_TEMPLATE/config.yml).
* **GitHub Discussions:** Enabled for design ideas, Q&A, and community support ([`SUPPORT.md`](SUPPORT.md)).
* **Private Vulnerability Reporting & Dependabot:** Both enabled (security alerts + weekly dependency updates via [`.github/dependabot.yml`](.github/dependabot.yml)).
* **Labels & Release Notes:** Labels defined in [`.github/labels.yml`](.github/labels.yml); release note categories defined in [`.github/release.yml`](.github/release.yml).
