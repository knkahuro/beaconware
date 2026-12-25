# SAAS — BAAS (Beacons As A Service)

Managed hosted tier of Beacon.io with SLA, billing and multi-tenant organizations.

## Purpose

Offer Beaconware infrastructure as a paid cloud service while keeping self-hosted Beacon.io free and open (MIT).

## Components

- `api/` — multi-tenant Beacon.io API deployment
- `billing/` — subscription and invoicing
- `orgs/` — organization and team management
- `monitoring/` — SLA uptime and health dashboards
- `onboarding/` — customer landing page and provisioning

## Tiers

| Tier | Price | Features |
|------|-------|----------|
| Self-hosted | Free | MIT-licensed Beacon.io, deploy yourself |
| BAAS Starter | Paid | Hosted API, dashboard, basic SLA |
| BAAS Pro | Paid | Multi-tenant orgs, priority support, higher SLA |

## Differences from self-hosted

- Managed deployment and updates
- Billing and invoicing
- Organization-level access control
- SLA-backed uptime
- Customer support

## License

Self-hosted software remains MIT. BAAS service terms are separate.