//! Structured domain knowledge for `ubicraft`:
//! pre-AI utopias, sci-fi post-work equilibria, West vs. PRC rollout mechanisms,
//! objections, and historical leisure-class parallels.

use serde::{Deserialize, Serialize};

/// A classical or pre-AI utopia compared against 2026-2041 robot abundance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UtopiaComparison {
    pub title: String,
    pub author: String,
    pub year: String,
    pub foresaw_ai_and_robots: bool,
    pub labor_assumption: String,
    pub why_weak_parallel: String,
}

/// A science-fiction post-work equilibrium.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SciFiEquilibrium {
    pub title: String,
    pub creator: String,
    pub abundance_engine: String,
    pub human_purpose_model: String,
    pub risk_or_failure_mode: String,
    pub p_utopia_lesson: String,
}

/// Region / governance model for UBI/UHI rollout comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RolloutRegion {
    West,
    Prc,
    GlobalConcept,
}

/// Concrete introduction mechanism for UBI or UHI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RolloutMechanism {
    pub name: String,
    pub region: RolloutRegion,
    pub stealth_gradual_path: String,
    pub strengths: String,
    pub constraints: String,
}

/// Economic or psychological objection to UBI/UHI with balanced counter-analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectionEntry {
    pub topic: String,
    pub objection: String,
    pub counter_argument: String,
    pub remaining_nuance: String,
}

/// Historical leisure-class parallel showing human life without wage labor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoricalParallel {
    pub group: String,
    pub era: String,
    pub what_they_did_instead_of_wages: String,
    pub takeaway_and_caveat: String,
}

/// Pre-AI utopias: none foresaw ubiquitous AI and cheap robots of all sizes.
#[must_use]
pub fn utopia_comparisons() -> Vec<UtopiaComparison> {
    vec![
        UtopiaComparison {
            title: "The Republic".to_string(),
            author: "Plato".to_string(),
            year: "~375 BCE".to_string(),
            foresaw_ai_and_robots: false,
            labor_assumption: "Rigid caste division with artisans and enslaved labor supporting philosopher-kings.".to_string(),
            why_weak_parallel: "Frees a tiny elite only by binding a permanent human underclass to physical toil.".to_string(),
        },
        UtopiaComparison {
            title: "Utopia".to_string(),
            author: "Thomas More".to_string(),
            year: "1516".to_string(),
            foresaw_ai_and_robots: false,
            labor_assumption: "Mandatory 6-hour universal manual workday and austere consumption.".to_string(),
            why_weak_parallel: "Assumes material scarcity is permanent; redistributes drudgery rather than automating it.".to_string(),
        },
        UtopiaComparison {
            title: "Phalansteries".to_string(),
            author: "Charles Fourier".to_string(),
            year: "1829".to_string(),
            foresaw_ai_and_robots: false,
            labor_assumption: "Gamified rotating human chores matched to personal passions.".to_string(),
            why_weak_parallel: "Still relies on humans doing every dirty and repetitive task, merely rotated faster.".to_string(),
        },
        UtopiaComparison {
            title: "Looking Backward".to_string(),
            author: "Edward Bellamy".to_string(),
            year: "1888".to_string(),
            foresaw_ai_and_robots: false,
            labor_assumption: "National 'Industrial Army' conscription from ages 21 to 45.".to_string(),
            why_weak_parallel: "Centralizes human labor under state command instead of replacing it with cheap bots.".to_string(),
        },
        UtopiaComparison {
            title: "News from Nowhere".to_string(),
            author: "William Morris".to_string(),
            year: "1890".to_string(),
            foresaw_ai_and_robots: false,
            labor_assumption: "Pastoral artisanal hand-craft rejecting heavy industry.".to_string(),
            why_weak_parallel: "Turns away from industrial productivity rather than harnessing robotic abundance.".to_string(),
        },
        UtopiaComparison {
            title: "A Modern Utopia".to_string(),
            author: "H.G. Wells".to_string(),
            year: "1905".to_string(),
            foresaw_ai_and_robots: false,
            labor_assumption: "Early industrial mechanization overseen by a voluntary 'Samurai' administrative elite.".to_string(),
            why_weak_parallel: "Glimpses machinery easing toil but assumes neither autonomous AI nor universal domestic/industrial bots.".to_string(),
        },
        UtopiaComparison {
            title: "Walden Two".to_string(),
            author: "B.F. Skinner".to_string(),
            year: "1948".to_string(),
            foresaw_ai_and_robots: false,
            labor_assumption: "Behavioral conditioning to sustain a 4-hour communal workday.".to_string(),
            why_weak_parallel: "Optimizes human psychological compliance to keep working instead of deploying capable robots.".to_string(),
        },
    ]
}

/// Science-fiction takes on post-work and post-scarcity equilibria.
#[must_use]
pub fn scifi_equilibria() -> Vec<SciFiEquilibrium> {
    vec![
        SciFiEquilibrium {
            title: "Star Trek".to_string(),
            creator: "Gene Roddenberry".to_string(),
            abundance_engine: "Matter replicators plus abundant fusion/antimatter energy.".to_string(),
            human_purpose_model: "Reputation and mastery economy: exploration, science, diplomacy, and craft (e.g., Sisko's restaurant).".to_string(),
            risk_or_failure_mode: "Relies on high civic ethos and idealized institutions that rarely show the messy transition decade.".to_string(),
            p_utopia_lesson: "Design prestige and mastery ladders that reward curiosity, care, and craft once survival is guaranteed.".to_string(),
        },
        SciFiEquilibrium {
            title: "The Culture".to_string(),
            creator: "Iain M. Banks".to_string(),
            abundance_engine: "Benevolent superintelligent Minds managing all production, logistics, and defense.".to_string(),
            human_purpose_model: "Radical autonomy: art, games, hedonism, exploration, or Contact / Special Circumstances for consequence.".to_string(),
            risk_or_failure_mode: "Existential boredom and the temptation to meddle in less-advanced societies to feel consequential.".to_string(),
            p_utopia_lesson: "Keep meaningful agency, games, and real creative stakes open to humans even when bots outperform us.".to_string(),
        },
        SciFiEquilibrium {
            title: "WALL-E".to_string(),
            creator: "Pixar (Andrew Stanton)".to_string(),
            abundance_engine: "Corporate-managed hyper-automation aboard the Axiom.".to_string(),
            human_purpose_model: "Passive consumption mediated by screens and hover-chairs.".to_string(),
            risk_or_failure_mode: "Physical atrophy, infantilization, and surrender of civic agency to autopilot.".to_string(),
            p_utopia_lesson: "Abundance without physical vitality, education, and democratic governance decays into gilded helplessness.".to_string(),
        },
        SciFiEquilibrium {
            title: "The Machine Stops".to_string(),
            creator: "E.M. Forster (1909)".to_string(),
            abundance_engine: "Subterranean automated infrastructure delivering all physical and social needs to isolated cells.".to_string(),
            human_purpose_model: "Second-hand lectures and remote communication without direct physical experience.".to_string(),
            risk_or_failure_mode: "Total loss of maintenance competence and systemic fragility when the infrastructure degrades.".to_string(),
            p_utopia_lesson: "Preserve human literacy, repair culture, and embodied real-world community alongside automation.".to_string(),
        },
        SciFiEquilibrium {
            title: "Last and First Men".to_string(),
            creator: "Olaf Stapledon (1930)".to_string(),
            abundance_engine: "Successive technological peaks across deep civilizational time.".to_string(),
            human_purpose_model: "Alternating eras of leisure, aesthetic refinement, crisis, and deliberate biological/social redesign.".to_string(),
            risk_or_failure_mode: "Comfort plateaus repeatedly breed stagnation or resource blind spots over long horizons.".to_string(),
            p_utopia_lesson: "Treat p(utopia) as an ongoing dynamic project, never a finished static paradise.".to_string(),
        },
    ]
}

/// West vs. PRC introduction mechanisms plus Elon Musk's UHI concept.
#[must_use]
pub fn rollout_mechanisms() -> Vec<RolloutMechanism> {
    vec![
        RolloutMechanism {
            name: "Negative Income Tax (NIT) & Expanded Demogrants".to_string(),
            region: RolloutRegion::West,
            stealth_gradual_path: "Expand child allowances and earned-income credits into an automatic tax-system floor that tapers smoothly as wages shrink.".to_string(),
            strengths: "Fits existing Western tax infrastructure; avoids welfare cliffs; politically easier to phase in incrementally.".to_string(),
            constraints: "Slow legislative coalitions; contested fiscal trade-offs across parties.".to_string(),
        },
        RolloutMechanism {
            name: "Sovereign Wealth, Resource & Compute Dividends".to_string(),
            region: RolloutRegion::West,
            stealth_gradual_path: "Model on the Alaska Permanent Fund: channel robot/compute rents and carbon fees into a universal citizen dividend that rises with automation.".to_string(),
            strengths: "Frames payouts as shared ownership of productivity rather than charity; high public legitimacy.".to_string(),
            constraints: "Requires ring-fenced revenue streams and multi-year capital accumulation.".to_string(),
        },
        RolloutMechanism {
            name: "SOE Dividends, Dibao Expansion & Programmable e-CNY".to_string(),
            region: RolloutRegion::Prc,
            stealth_gradual_path: "Combine State-Owned Enterprise (SOE) automation profits, expanded dibao floors, municipal consumption vouchers, and programmable digital yuan (e-CNY) transfers.".to_string(),
            strengths: "Rapid administrative deployment without Western legislative gridlock; programmable vouchers can target excess-capacity sectors to contain inflation.".to_string(),
            constraints: "Official PRC policy has historically resisted unconditional 'welfarism'; programmable money raises autonomy and privacy trade-offs.".to_string(),
        },
        RolloutMechanism {
            name: "Elon Musk's Universal High Income (UHI)".to_string(),
            region: RolloutRegion::GlobalConcept,
            stealth_gradual_path: "As cheap, capable robots of all sizes drive marginal production costs near zero, a modest dividend buys an abundant high-living-standard basket.".to_string(),
            strengths: "Captures the deflationary power of mass robotics -- real purchasing power rises even faster than nominal payouts.".to_string(),
            constraints: "Positional and physical-atom bottlenecks (prime housing, land, grid energy) do not hit zero marginal cost automatically; meaning crisis remains.".to_string(),
        },
    ]
}

/// Core objections to UBI/UHI paired with balanced counter-arguments.
#[must_use]
pub fn objections() -> Vec<ObjectionEntry> {
    vec![
        ObjectionEntry {
            topic: "Inflationary Effects".to_string(),
            objection: "Handing everyone cash will trigger runaway inflation and wipe out the transfer.".to_string(),
            counter_argument: "If UBI replaces displaced wages (funded by automated capital/compute rents rather than deficit top-ups), total demand does not surge -- and cheap robotics is strongly deflationary on manufactured goods.".to_string(),
            remaining_nuance: "Deficit-financed top-ups during full employment or inelastic supply bottlenecks (urban housing, energy, healthcare) can still push localized prices up.".to_string(),
        },
        ObjectionEntry {
            topic: "Joe Schmoe Without a Hamster Wheel".to_string(),
            objection: "Ordinary people will collapse into apathy, addiction, or despair without mandatory wage employment.".to_string(),
            counter_argument: "Wage labor is historically recent; aristocrats, rentiers, retirees, and civic volunteers built rich status and social lives without a paycheck, and robots free time for craft, care, science, and community.".to_string(),
            remaining_nuance: "Historical leisure classes enjoyed elite status; society still needs accessible civic, creative, and physical arenas so universal leisure yields agency rather than WALL-E passivity.".to_string(),
        },
    ]
}

/// Historical leisure-class parallels.
#[must_use]
pub fn historical_parallels() -> Vec<HistoricalParallel> {
    vec![
        HistoricalParallel {
            group: "Non-Working Aristocracy of Versailles".to_string(),
            era: "17th-18th Century France".to_string(),
            what_they_did_instead_of_wages: "Court diplomacy, patronage of music and theater, architecture, salons, etiquette, and intellectual competition.".to_string(),
            takeaway_and_caveat: "Proves non-working humans invent intense status games and culture; caveat: funded by feudal extraction rather than robots.".to_string(),
        },
        HistoricalParallel {
            group: "Idle Rich Minority of the Gilded Age".to_string(),
            era: "Late 19th - Early 20th Century".to_string(),
            what_they_did_instead_of_wages: "Analyzed by Thorstein Veblen: conspicuous leisure, art collecting, sport, clubs, travel, and large-scale philanthropy.".to_string(),
            takeaway_and_caveat: "Remained quite content without wage toil; caveat: exclusivity itself was part of their status signaling.".to_string(),
        },
        HistoricalParallel {
            group: "Midwestern 'Ladies Who Lunch' & Civic Volunteers".to_string(),
            era: "Mid-20th Century USA".to_string(),
            what_they_did_instead_of_wages: "Mock and real charitable work, hospital/museum boards, civic clubs, neighborhood organizing, and social hosting.".to_string(),
            takeaway_and_caveat: "Demonstrates that unpaid civic and social rituals provide daily structure and community standing outside the labor market.".to_string(),
        },
    ]
}

/// A post-work human purpose and civic design pillar ("what will we do all day?").
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeaningPillar {
    pub arena: String,
    pub activities: String,
    pub status_signal: String,
    pub guard_against: String,
}

/// Concrete post-work meaning arenas for a p(utopia) society.
#[must_use]
pub fn meaning_pillars() -> Vec<MeaningPillar> {
    vec![
        MeaningPillar {
            arena: "Mastery, Craft & Hospitality".to_string(),
            activities: "Cooking, woodworking, music, gardening, restoration, bespoke design (the Star Trek Sisko's Restaurant model).".to_string(),
            status_signal: "Peer respect for skill, taste, and human authenticity rather than hourly billings.".to_string(),
            guard_against: "Passive consumption where every experience is pre-packaged by corporate autopilots.".to_string(),
        },
        MeaningPillar {
            arena: "Citizen Science, Open Research & Exploration".to_string(),
            activities: "Field biology, astronomy, local ecology, open-source engineering, space and ocean exploration.".to_string(),
            status_signal: "Discoveries, datasets, and mentorship shared in open knowledge commons.".to_string(),
            guard_against: "Outsourcing all curiosity to AIs while humans forget how to ask questions.".to_string(),
        },
        MeaningPillar {
            arena: "Civic Stewardship & Human Care".to_string(),
            activities: "Mentoring youth, elder companionship, neighborhood councils, local democracy, animal welfare.".to_string(),
            status_signal: "Trust, reciprocity, and visible stewardship of shared places (modernizing the civic volunteer tradition).".to_string(),
            guard_against: "Atomized isolation in automated pods (The Machine Stops failure mode).".to_string(),
        },
        MeaningPillar {
            arena: "Embodied Vitality, Sport & Adventure".to_string(),
            activities: "Endurance sports, martial arts, mountaineering, dance, wilderness expeditions, physical games.".to_string(),
            status_signal: "Health, resilience, teamwork, and physical mastery.".to_string(),
            guard_against: "Hover-chair physical atrophy (the WALL-E Axiom failure mode).".to_string(),
        },
        MeaningPillar {
            arena: "Art, Salons, Games & Cultural Patronage".to_string(),
            activities: "Interactive storytelling, theater, competitive strategy games, architecture, salons, philosophical debate.".to_string(),
            status_signal: "Originality, humor, aesthetic daring, and cultural contribution (The Culture & Versailles without feudal extraction).".to_string(),
            guard_against: "Existential boredom and cynical detachment once material scarcity ends.".to_string(),
        },
    ]
}

/// Global South transition case study examining extreme rural/urban poverty,
/// low baseline p(hope), PRC solar/battery/electronics deflation, and the uplift-vs-sink fork.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalSouthCase {
    pub country: String,
    pub poverty_context: String,
    pub sink_risk: String,
    pub prc_hardware_leapfrog: String,
    pub transfer_and_dpi_rails: String,
    pub uplift_path: String,
}

/// Global South case studies (India and Nigeria) -- the decisive test of p(utopia).
#[must_use]
pub fn global_south_cases() -> Vec<GlobalSouthCase> {
    vec![
        GlobalSouthCase {
            country: "India (Rural Villages & Urban Informal Settlements)".to_string(),
            poverty_context: "Hundreds of millions in smallholder agriculture and urban informal labor where baseline p(hope) is low and traditional manufacturing/BPO ladders face AI disruption.".to_string(),
            sink_risk: "Premature deindustrialization (Dani Rodrik) plus AI automation of call centers, coding, and back-office BPO exports could squeeze formal job growth while leaving informal urban slums without a tax-funded safety net.".to_string(),
            prc_hardware_leapfrog: "Ultra-cheap PRC solar PV, LFP battery packs, power electronics, electric 2/3-wheelers, and sub-$1k solar-charged farm micro-bots (weeding, irrigation, cold-chain storage) slash energy, water, and food-spoilage costs off-grid.".to_string(),
            transfer_and_dpi_rails: "India Stack (Aadhaar biometric ID + UPI instant zero-fee payments + Jan Dhan bank accounts) already delivers Direct Benefit Transfers (DBT) at massive scale with minimal leakage -- ready-made plumbing for a universal dividend.".to_string(),
            uplift_path: "Combine cheap PRC solar/battery microgrids + open-weight offline AI medical/tutoring phones + small rugged farm/sanitation bots + UPI-delivered citizen dividends funded by digital/compute/resource rents.".to_string(),
        },
        GlobalSouthCase {
            country: "Nigeria (Lagos Informal Megacity & Northern Rural Belt)".to_string(),
            poverty_context: "Rapid youth population growth, severe grid unreliability (heavy diesel-generator dependence), high inflation, and deep rural and urban-slum poverty with low institutional p(hope).".to_string(),
            sink_risk: "Narrow non-oil tax base, sovereign debt pressure, currency instability, and zero legacy industrial export ladder risk a two-tier planet where rich/PRC hubs enter UHI while capital-poor states are left behind.".to_string(),
            prc_hardware_leapfrog: "Cheap PRC solar panels, LFP inverters, and Chinese electronics are already triggering a grassroots solar leapfrog replacing expensive diesel generators; rugged low-cost solar micro-bots for water purification, agriculture, and micro-construction can follow the exact same import channel.".to_string(),
            transfer_and_dpi_rails: "Explosive mobile-money and fintech adoption (OPay, PalmPay, Moniepoint, NIN) enables direct phone-to-citizen cash transfers bypassing weak legacy banking infrastructure.".to_string(),
            uplift_path: "Ring-fenced energy/mineral + global compute-commons dividends delivered over mobile money, paired with tariff-free PRC solar/battery/micro-bot imports and open-weight local-language AI tutors and health triage.".to_string(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn none_of_the_pre_ai_utopias_foresaw_robots() {
        let items = utopia_comparisons();
        assert!(items.len() >= 7);
        assert!(items.iter().all(|u| !u.foresaw_ai_and_robots));
    }

    #[test]
    fn scifi_canon_includes_all_five_requested_works() {
        let titles: Vec<String> = scifi_equilibria().into_iter().map(|s| s.title).collect();
        for required in [
            "Star Trek",
            "The Culture",
            "WALL-E",
            "The Machine Stops",
            "Last and First Men",
        ] {
            assert!(
                titles.iter().any(|t| t == required),
                "missing sci-fi equilibrium: {required}"
            );
        }
    }

    #[test]
    fn rollout_mechanisms_cover_west_prc_and_uhi() {
        let items = rollout_mechanisms();
        assert!(items.iter().any(|m| m.region == RolloutRegion::West));
        assert!(items.iter().any(|m| m.region == RolloutRegion::Prc));
        assert!(items.iter().any(|m| m.name.contains("UHI")));
    }

    #[test]
    fn historical_parallels_include_versailles_gilded_age_and_ladies_who_lunch() {
        let items = historical_parallels();
        assert_eq!(items.len(), 3);
        assert!(items.iter().any(|p| p.group.contains("Versailles")));
        assert!(items.iter().any(|p| p.group.contains("Gilded Age")));
        assert!(items.iter().any(|p| p.group.contains("Ladies Who Lunch")));
    }

    #[test]
    fn meaning_pillars_cover_five_post_work_arenas() {
        let items = meaning_pillars();
        assert_eq!(items.len(), 5);
        assert!(items
            .iter()
            .all(|p| !p.arena.is_empty() && !p.guard_against.is_empty()));
    }

    #[test]
    fn global_south_cases_cover_india_and_nigeria_with_prc_solar_factor() {
        let cases = global_south_cases();
        assert_eq!(cases.len(), 2);
        assert!(cases.iter().any(|c| c.country.contains("India")));
        assert!(cases.iter().any(|c| c.country.contains("Nigeria")));
        assert!(cases
            .iter()
            .all(|c| c.prc_hardware_leapfrog.contains("PRC solar")));
    }
}
