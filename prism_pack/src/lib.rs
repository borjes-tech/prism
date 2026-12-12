//! Prism packs: ready-made dashboards for the apps that are installed.

mod install;
mod packs;

use aether_sdk::prelude::*;

#[derive(Deserialize)]
struct Code {
    /// The pack's code; `id` is accepted so a list row action can send it.
    #[serde(alias = "id")]
    code: String,
}

handler! {
    /// Installs the packs of every installed app, in one call. Slow with many apps: install and upgrade
    /// run one `seed_<code>` command per pack instead, so each gets its own call time limit.
    fn seed_packs(_: Empty) -> Value { install::seed() }

    fn seed_crm_sales(_: Empty) -> Value { install::seed_one("crm_sales") }
    fn seed_crm_leads(_: Empty) -> Value { install::seed_one("crm_leads") }
    fn seed_helpdesk_tickets(_: Empty) -> Value { install::seed_one("helpdesk_tickets") }
    fn seed_helpdesk_sla(_: Empty) -> Value { install::seed_one("helpdesk_sla") }
    fn seed_hr_hiring(_: Empty) -> Value { install::seed_one("hr_hiring") }
    fn seed_hr_leave(_: Empty) -> Value { install::seed_one("hr_leave") }
    fn seed_erp_sales(_: Empty) -> Value { install::seed_one("erp_sales") }
    fn seed_erp_purchasing(_: Empty) -> Value { install::seed_one("erp_purchasing") }
    fn seed_erp_stock(_: Empty) -> Value { install::seed_one("erp_stock") }
    fn seed_gl_activity(_: Empty) -> Value { install::seed_one("gl_activity") }
    fn seed_gl_cash(_: Empty) -> Value { install::seed_one("gl_cash") }

    /// The packs, whether their app is installed, and whether they have been installed here.
    fn list_packs(_: Empty) -> Vec<Value> { install::list() }

    fn install_pack(input: Code) -> Value { install::install_by_code(&input.code) }
}
