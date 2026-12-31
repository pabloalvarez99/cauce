#!/usr/bin/env python3
"""When it rained upstream of the past events, for WARNING_TIME.md.

Reads the raw ERA5 downloads of scripts/fetch.py and prints local hours.
"""
import datetime as dt
import json
import os
from pathlib import Path

DATA = Path(os.environ.get("CAUCE_DATA", Path(__file__).resolve().parent.parent / "raw-data"))
# Download name, box upstream of the town (south, north, west, east), UTC offset.
EVENTS = [
    ("atacama-2015", (-26.75, -25.75, -70.25, -69.0), -3),
    ("mataquito-2023-06", (-35.5, -34.75, -71.25, -70.25), -4),
]


def mean_rain(points, event):
    """Mean rain of each hour, mm. A lost value stops it instead of counting as a dry hour."""
    for p in points:
        for hour, mm in enumerate(p["rain"]):
            if mm is None or not 0 <= mm < float("inf"):
                raise ValueError(f"{event}: rain at {p['time'][hour]}: {mm!r} is not a number of zero or more")
    return [sum(p["rain"][i] for p in points) / len(points) for i in range(len(points[0]["time"]))]


def main():
    for event, (south, north, west, east), offset in EVENTS:
        points = []
        for path in sorted((DATA / "rain" / event).glob("*.json")):
            found = json.loads(path.read_text())
            points += found if isinstance(found, list) else [found]
        inside = [p["hourly"] for p in points
                  if south <= p["latitude"] <= north and west <= p["longitude"] <= east]
        hours = inside[0]["time"]
        rain = mean_rain(inside, event)

        def local(i):
            return (dt.datetime.fromisoformat(hours[i]) + dt.timedelta(hours=offset)).strftime("%d %H:%M")

        done = 0.0
        half = next(i for i, mm in enumerate(rain) if (done := done + mm) >= sum(rain) / 2)
        onset = next(i for i, mm in enumerate(rain) if mm >= 1)
        peak = max(range(len(rain)), key=rain.__getitem__)
        print(f"{event}: {len(inside)} points, {sum(rain):.0f} mm; 1 mm/h from {local(onset)}; "
              f"peak hour {local(peak)}; half of the rain by {local(half)}")


if __name__ == "__main__":
    main()
