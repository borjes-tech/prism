# Changelog

Notable changes to Prism, newest first. Dates are commit dates.

## 2026-12-17

- 2026-12-17: `prism_dashboard` 0.2.0: Dashboards opens in the sidebar into All and each dashboard (needs an Aether with `menu_children`), and has a new chart icon.
- 2026-12-17: `prism` 0.3.2, `prism_alert` 0.1.2, `prism_dashboard` 0.1.3, `prism_pack` 0.2.3: declare the Aether versions they work with (`aether = ">=0.0.1, <=1.0.0"`).

## 2026-12-13
- New sidebar icons for Workbooks, Metrics, Alerts and Ready-made. `prism` 0.3.1, `prism_alert` 0.1.1,
  `prism_pack` 0.2.2.

## 2026-12-12
- A chart can choose its library (LayerChart, Carbon Charts or TanStack Charts); needs Aether 0.4.0. `prism` 0.3.0.
- Fixed: installing the ready-made packs ran past the plugin call time limit and left no dashboards. Each pack
  now has its own install command. `prism_pack` 0.2.1.

## 2026-11-29
- Carbon chart kinds.
- Chart distribution values are paged and shared across groups.

## 2026-10-31
- Updated plugin logos, models and pages; new features.

## 2026-10-21
- Initial Prism plugin with core functionality and documentation.
