---
id: "0001"
title: "Imports read local files only"
status: accepted
date: 2026-09-01
---

## Context

Imports run on the customer's own server, often without internet access,
and their files hold customers' addresses.

## Decision

An import reads the file it is given and the local database only. It
never calls a network service: no HTTP request, no external API.

## Consequences

- An import works offline and sends no customer data out.
- Enriching data (geocoding, validation) is a separate, opt-in job.

## Alternatives considered

- Geocoding during the import: faster to build, but it sends every
  address to a third party.
