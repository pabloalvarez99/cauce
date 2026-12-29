# Which towns next

Written and committed before the places were put in this order. It was not
written blind: the same work had already built the history table and the table
of official documents, so which places have records and documents was partly
known. Nothing had been sorted or counted by these rules.

The order says where to work next. It is not a hazard level, and a place low in
it, or not in it, is not safer.

## Candidates

Every comuna and place name in the three `data/towns/*-places.csv` lists, except
Chañaral and Copiapó, which already have an event worked in `data/events`. Two
localities with the same name in one comuna count as one place, with their
people added up.

## Order

Each rule only decides among places the rules before it left tied. There are no
weights.

1. **Recorded history** (`data/towns/history.csv`): first the places a published
   record names (the place, its sector or its quebrada); then those with records
   about their comuna only; then those with no record.
2. **Official plan published**: first the places with **none** in
   `data/official-maps.csv`, because their people have less to read today. A
   plan is a row whose title says "Plan Regulador" or "Plan Comunal", drafts and
   their studies included; we did not check that any is in force.
3. **People exposed**: more people first, counted as `people_within_200_m` of
   the places list (census blocks within 200 m of a watercourse). That is
   distance, not hazard. In Antofagasta it uses the official network only, so
   its counts are not comparable with the other two regions.
4. Ties: by comuna and place name.

The number of records of a place does not count: it says more about what was
published and searched than about the place.
