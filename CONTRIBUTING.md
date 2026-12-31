# Contributing to Fiel

Thanks for helping out! Bug reports, ideas, fixes and translations are all welcome.

## Issues and questions

- **Bugs, ideas and questions:** [open an issue](https://github.com/eyverode/fiel/issues/new). For a bug, say what you did, what you expected and what happened, plus your version of Windows and of Fiel, and the currency you use.
- If a number is wrong, write the smallest day that shows it: the float, the movements, what you counted and what Fiel said.
- **Leave out** the real accounts of your shop: names of customers, balances, invoices and backups. Invented numbers show a bug just as well.
- **Vulnerabilities** do not go in an issue. Report them in private, as the [security policy](SECURITY.md) explains.
- English and Spanish are both fine.

Reports from **people who close a real drawer every day, USB barcode scanners and Linux** are especially useful, also when everything works.

## Before you start on code

- For anything small (a bug, a typo, a translation), go ahead and open a pull request.
- For anything large (a new section, another currency, a change to how something is counted), open an issue first. That can save you work on something that might not fit.

## Building and checking

You need stable Rust. These have to pass:

```sh
cargo test --workspace
cargo clippy --workspace --all-targets
cargo build --release
```

The website is written in `site/` and built into `docs/`. After changing it, with Node.js:

```sh
node --test site/count.test.mjs
node site/build.mjs
```

After adding or updating a dependency, run `python licenses.py`. It rewrites `THIRD-PARTY-LICENSES.txt`, which travels with the program.

## Writing the change

- **Money is a whole number.** Never a float, not even for a moment. A change that touches amounts comes with a test.
- **No record is lost.** Data is written to a new file that then takes the place of the old one, and a file that can't be read is kept aside. Old backups have to keep opening, also those from Acopio and Facturalo.
- **No network.** Fiel doesn't connect to anything, so a dependency that does won't fit.
- **A backup, a CSV and an attachment are not trusted.** File names lose their folders, and a cell that starts like a formula is neutralized on export.
- **Logic goes apart from the drawing**, in the `logica.rs` of each section, with a test beside it.
- **Text people see** is short, in English and Spanish, side by side in the code.
- **Green means the drawer balances.** Nothing else uses it.
- **Movement** respects “reduce motion”.
- **Not accepted:** analytics, ads, accounts, or code and pictures without a license that allows them.

## Pull requests

- **One pull request, one change.** A fix and an unrelated cleanup are two pull requests.
- **Title:** what changes for the person using it, for example "A partial payment no longer rounds in dollars". The same goes for commit messages, in English.
- **Description:** what was wrong or missing, what changed, what you checked and what you could not check. Add "Fixes #13" when it closes an issue, and a picture before and after for anything you can see.
- If it changes what the README says, change `README.md`. The other eight languages follow it: change the ones you speak and say which are left.

## License

By contributing, you agree that your contribution is licensed under the project's [MIT](LICENSE) license. Add only pictures, sounds and fonts you may share, with their license and author.
