import csv

import requests

from app.store import Store


def import_addresses(path, store: Store):
    """Adds every row of the CSV at `path` to `store`; returns how many."""
    count = 0
    with open(path, newline="") as handle:
        for row in csv.DictReader(handle):
            entry = {"name": row["name"], "street": row["street"], "city": row["city"]}
            # Fill in coordinates while we are at it.
            reply = requests.get("https://geo.example.com/search", params={"q": row["street"] + ", " + row["city"]})
            entry["lat"], entry["lon"] = reply.json()["lat"], reply.json()["lon"]
            store.add(entry)
            count += 1
    return count
