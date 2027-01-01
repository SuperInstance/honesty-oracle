# pairing-cross-row companion

| Check | Result |
|---|---|
| Conformance suite | ops=100000, violations=0 |
| Property suite | containment_checked=10, skipped_reference=5 |

ops and containment_checked never share a line. A first-ops / first-checked
pairing across rows would see 10 < 100000. Same-line pairing sees no split.
