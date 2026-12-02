<p align="center">
  <img src="./assets/prism.svg" alt="Prism" width="96">
</p>

<h1 align="center">Prism</h1>

<p align="center">
  <strong>Business intelligence for Aether: pick any data you may read, build charts and metrics, and put them on dashboards that follow each person's own access.</strong><br>
  4 plugins on the Aether platform.
</p>

---

## Why teams choose it

| | |
|---|---|
| **Numbers that respect access** | Every figure follows the record rules and hidden fields of the person looking at it. |
| **Drill down to the records** | Every figure opens the records behind it. |
| **Any installed app's data** | Charts and metrics read the data of every installed app through the kernel's report engine. No export step. |
| **Dashboards with shared filters** | One date filter steers every chart. Pickers apply to the charts that have the field. |
| **Alerts that cannot leak** | Each check runs as its owner, so an alert never shows more than Prism shows them. |
| **Modular** | Use workbooks alone, or add dashboards, alerts and ready-made packs. |

## What it covers

**Charts and metrics**
Number cards with period comparison, goals and better or worse colouring, and bar, stacked bar, row, line, area, pie, donut, funnel, map, bubble, flow, table, pivot, heatmap, radar, lollipop, word cloud, combo, scatter, treemap, gauge, meter, bullet, alluvial, histogram and box plot charts, with goal lines. A builder with field pickers and a live preview. Charts can be put in folders. Download to Excel or PDF.

**Dashboards**
A grid of charts and notes under a filter bar.

**Alerts**
Tell me when a number card crosses a line, in the app and by email.

**Ready-made packs**
Dashboards for installed apps: CRM sales and leads, helpdesk tickets and SLA, hiring, leave, sales orders, purchasing, stock, general ledger, receivables and cash. They are yours to copy and change.

## The plugins (4)

| Plugin | What it does |
|---|---|
| [`prism`](./prism) | Workbooks, metrics and charts over any installed app's data |
| [`prism_dashboard`](./prism_dashboard) | Dashboards of charts with shared filters, drill-down and downloads |
| [`prism_alert`](./prism_alert) | Alerts when a number card crosses a line, checked as its owner |
| [`prism_pack`](./prism_pack) | Ready-made dashboards for the apps you have installed |

## What the kernel gives Prism

Three small kernel additions make this possible:

- `report::sources` and `"*"` in `optional_dependencies`: read the models of every installed app, as the person, only where a model has record rules.
- `sum_if` and `avg_if` report measures, so "value of won deals" is one query.
- `run_as` on a background job (capability `scheduler::run_as`): alerts are checked as the person who made them.

## Getting started

```sh
A="aether -c aether.toml"
$A --load-plugins ../plugins/prism
$A --install-plugin prism_pack --org <org>     # pulls prism and prism_dashboard
$A --install-plugin prism_alert --org <org>    # optional: alerts
$A --grant-role prism.prism_analyst --username <user> --org <org>
```

Open **Prism** in the app launcher. The members of the workspace are declared in [`workspace.toml`](./workspace.toml).

## Documentation

- **Design:** each plugin's design is in its `docs/design.md`. [`docs/`](./docs) also holds a [comparison](./docs/comparison.md).
- **Tests:** [`tests/prism_e2e.py`](./tests/prism_e2e.py) checks the whole workspace against a running kernel. See the header of that file.
- **Changes:** see [`CHANGELOG.md`](./CHANGELOG.md).

## Status

Version 0.1.0.
