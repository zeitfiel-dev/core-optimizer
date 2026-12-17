# Privacy Policy

**Core Optimizer** is designed to run completely locally on your Windows PC.

## What We Collect
**Nothing.** Core Optimizer has:
- No analytics or telemetry
- No advertising or tracking SDKs
- No user accounts or login requirements
- No automatic background uploads of personal files, hardware IDs, or usage data

## Network Requests
Core Optimizer only makes outbound network requests when you explicitly trigger a feature that requires the internet:
- **Smart DNS & Latency Test:** Measures latency (ICMP/DNS/TCP) to well-known public DNS providers (Cloudflare, Google Public DNS, AdGuard DNS, OpenDNS, Quad9) to rank responsiveness on your connection.
- **Check for Updates:** When you click **Check for Updates**, Core Optimizer sends a read-only `GET` request to the GitHub Releases API (`https://api.github.com/repos/zeitfiel-dev/core-optimizer/releases/latest`, or the repository you configured) with `User-Agent: CoreOptimizer/<version>`.
- **Driver Update Check:** When you click **Check Updates** in the Drivers view, Core Optimizer calls Windows' built-in `Microsoft.Update.Session` COM API (`IsInstalled=0 and Type='Driver'`) to query pending driver updates from Windows Update. It never runs in the background.

## Local Storage
Settings, reversible configuration snapshots, and Recycle Bin session logs are stored exclusively on your own machine under `%APPDATA%\CoreOptimizer\`. You can delete that folder at any time to remove all saved state.

## Diagnostic Reports
When exporting a diagnostic summary, Core Optimizer automatically masks usernames, computer names, local IP addresses, email addresses, and Windows SIDs before writing or copying the report.

## Contact
If you have questions about privacy, please open an issue at https://github.com/zeitfiel-dev/core-optimizer/issues.
