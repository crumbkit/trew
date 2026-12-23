# The compliance-results.sh scripts that `trew results from-jobs` replaces

Each folder holds one repository's script, copied byte for byte, and a
standards.toml whose `[[job]]` entries hold the script's table: which job
judges which rule and which case of the suite `gates`. The rules and cases
are declared as local rules and as cases of a suite named after their
standard, so the test needs none of the repository's adopted standards.
tests/cli/compliance_scripts.rs runs each script and `from-jobs` over every
combination of the jobs' results and requires the same entries. The
folders go when the last repository deletes its script.

- `trew/`: crumbkit/trew at f13997b22b16f2fd40fdfd99ca2633ffe791852d, scripts/compliance-results.sh
- `crumbkit/`: crumbkit/crumbkit at adb90db9f70c8d87efa4ec952668091d74b73cf1, .github/scripts/compliance-results.sh
- `compliance-site/`: crumbkit/compliance-site at 92f0912ff83379f25733918053d33626186a91ef, scripts/compliance-results.sh
- `crumbkit-ui/`: crumbkit/crumbkit-ui at f3aab22b3a8c31f7cb185d5486901d973ed07af6, scripts/compliance-results.sh
- `deadband/`: crumbkit/deadband at acbe6e0321bcfd8de3c250e7772c135f114881ba, scripts/compliance-results.sh
- `flare/`: crumbkit/flare at a2f83702ab728b01aacfd2e6d608e70ecb29bd8b, scripts/compliance-results.sh
- `flightdeck/`: crumbkit/flightdeck at 589ec7cfb5e0835b8289e2eb9e365821ed987469, scripts/compliance-results.sh
- `multiverse/`: crumbkit/multiverse at 8a451c5f5bf21c55e4494d07f3b970215e9b705f, scripts/compliance-results.sh
- `starmap/`: crumbkit/starmap at 27a5817d730a7c170c1f0b37af773f3fd06dcf7b, scripts/compliance-results.sh

Two differences are known. Seven scripts spell the code of a `not_run`
entry with their own name, such as `deadband::lanes::cancelled`, where
`from-jobs` writes `trew::lanes::cancelled`. crumbkit's script also fails
KIT-8, KIT-USE-1 and KIT-USE-2 whatever its jobs did, which no job judges,
so `from-jobs` gives no entry for them.
