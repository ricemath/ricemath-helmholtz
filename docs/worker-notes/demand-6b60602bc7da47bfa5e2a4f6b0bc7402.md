Plan: point CI gate job at shared ricemath-gate image by digest, full checkout, safe.directory line.
Reduce gate-setup.sh to cargo fetch only; update gate-prerequisites.mjs cases.
Run node --test and check gate-setup.sh; do not run full gate (time limit).
