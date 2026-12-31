# Security Policy

## Supported Versions

| Version | Supported |
| ------- | --------- |
| [Latest release](https://github.com/eyverode/fiel/releases/latest) | Yes |
| Anything older | No |

Fiel never goes online, so it cannot tell you about a new version: get the [latest release](https://github.com/eyverode/fiel/releases/latest) before you report.

## Reporting a Vulnerability

Please don't report security vulnerabilities through public GitHub issues or pull requests.

Instead, report them through GitHub's [private vulnerability reporting](https://github.com/eyverode/fiel/security/advisories/new). You can find out more about the process [here](https://docs.github.com/en/code-security/security-advisories/guidance-on-reporting-and-writing-information-about-vulnerabilities/privately-reporting-a-security-vulnerability).

Say which version you used, the steps to repeat it and what someone could get from it. Leave out the real accounts of your shop: a backup with invented records is enough.

You should get a reply within 7 days. If the vulnerability is accepted, a fix will be released and a security advisory published, crediting you unless you ask not to be. If it's declined, you'll be told why.

Please don't disclose the vulnerability publicly until a fix has been released.

## What counts

- A backup or a CSV that runs code, or that reads or writes files outside Fiel's own folder.
- An attachment name in a backup that makes Fiel open or copy a file from somewhere else.
- An exported CSV with a cell that a spreadsheet runs as a formula.
- Fiel connecting to the internet, for any reason.
- A file that makes Fiel lose or change records without asking.

## What doesn't

- What is inside a file you attach to an invoice. Fiel opens it with the program your computer uses for it, and doesn't check whether it is safe.
- Someone who uses your Windows account reading or changing the records. They are in `%APPDATA%\cierre`, unencrypted and with no password, and a closed day can be reopened. Fiel is a notebook, not a safe.
- A backup you import on purpose replacing what you had. Export one first.
- Windows warning that the publisher is unknown. The program isn't signed; `SHA256SUMS.txt`, in the same release, lets you check the download.
- A computer that is already under someone else's control.
