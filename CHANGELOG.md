# Changelog

## Unreleased

No version has been released. This is what `main` holds, taken from its history.

### Page
- Towns of Antofagasta, Atacama and Coquimbo with the official river network over the relief, computed drainage lines in Atacama and Coquimbo only, and a printable sheet with SENAPRED's advice and the numbers 131, 132 and 133.
- What happened before at each place, from dated official records, and links to official evacuation plans and hazard documents.
- A viewer for Atacama 2015 with the relief and the satellite mud footprint (its water is being recomputed), and a dam break compared with the exact solution.
- Spanish and English. Without signal it opens once the first visit has finished saving it, with the town maps of Atacama; another region's maps are saved when it is picked with signal. Checked with keyboard, large text and a slow connection.

### Safety
- What to do comes before anything it warns about. Each plan whose route must not be taken says so before its link.
- The failed Licantén test is stated above everything. No discharge is computed from rain to warn or forecast.

### Fixed
- The water solver could create water on a slope. It now takes the step again and stops on an unbalanced budget. Earlier Chañaral frames were withdrawn.
- A depth that cannot be read shows as no data, never as dry.

### Engine and data
- Shallow water solver checked against exact solutions, with the same bits natively and in WebAssembly on the one test case that compares them.
- Reproducible downloads of elevation, rain, gauges and satellite inputs, listed with their licences in `DATA.md`.
