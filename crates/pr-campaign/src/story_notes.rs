use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChapterDossier {
    pub chapter: u8,
    pub district_name: String,
    pub optics_focus: String,
    pub briefing: String,
    pub hazard_note: String,
}

/// Returns architectural and optical briefing dossiers for all six elevated city chapters.
pub fn chapter_dossiers() -> Vec<ChapterDossier> {
    vec![
        ChapterDossier {
            chapter: 1,
            district_name: "Dawn Viaduct".into(),
            optics_focus: "Magnification, Zeroing, Breath Hold, Four Target Classes".into(),
            briefing: "Lower-tier pedestrian viaducts linking the old transit sheds. Calm morning air allows clean baseline calibration across stationary sensors, hover drones, signal banners, and armored mechanical plates.".into(),
            hazard_note: "Parapet ledges require lateral stepping to clear foreground cover.".into(),
        },
        ChapterDossier {
            chapter: 2,
            district_name: "Mist Gantry".into(),
            optics_focus: "Crosswind Lead, Periodic Orbits, Harmonic Sway".into(),
            briefing: "Exposed steel gantry spans suspended in coastal thermal mist. Aerial drones patrol linear, elliptical, figure-eight, and dwell-shuttle tracks while lateral winds curve uncompensated pulses.".into(),
            hazard_note: "Monitor horizontal crosswind vectors and spatial shear turbulence before firing.".into(),
        },
        ChapterDossier {
            chapter: 3,
            district_name: "Amber Foundry".into(),
            optics_focus: "Circuit Breakers, Protective Screens, Start Gates, Thin Louvers".into(),
            briefing: "Heavy industrial smelters and shuttered bridge housings. Power switches disengage energy shutters, mechanical gates open strict timing windows, and thin louvers punish rushed sightlines.".into(),
            hazard_note: "Start-gated sensors reject hits arriving outside their calibrated tick span.".into(),
        },
        ChapterDossier {
            chapter: 4,
            district_name: "Glass Refractor".into(),
            optics_focus: "Survey Reflector Chains, Refracting Volumes, Noncontact Decks".into(),
            briefing: "High-altitude optical test terraces glazed with refractive vapor fields and precision mirror arrays. Direct paths are blocked, and pressurized central decks prohibit foot contact.".into(),
            hazard_note: "Stepping onto restricted red terraces locks the exit beacon until reset.".into(),
        },
        ChapterDossier {
            chapter: 5,
            district_name: "Sodium Overpass".into(),
            optics_focus: "Capacitor Caps, Split Vantages, Time Convergence".into(),
            briefing: "Elevated highway interchanges under sodium floodlamps. Strict pulse capacitor limits forbid wasted shots while split skybridges force rooftop repositioning mid-sequence.".into(),
            hazard_note: "Plan optional calibration prism shots only when capacitor budget permits.".into(),
        },
        ChapterDossier {
            chapter: 6,
            district_name: "Zenith Dusk".into(),
            optics_focus: "Delayed Causal Resonators, Multi-Path Synchronization".into(),
            briefing: "Uppermost spire skyline above the city cloud deck. Acoustic-optical resonators buffer incoming pulses and re-emit secondary beams after fixed delays, demanding tight causal choreography.".into(),
            hazard_note: "Single-tick timing errors on the Zenith gate cause buffered beams to miss the window.".into(),
        },
    ]
}
