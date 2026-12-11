// Miele KM6839 — Induction hob
// Port of the zigbee-herdsman-converters definition (src/devices/miele.ts, "KM6839").

import "local";

device(#{
    fingerprint: [
        #{ manufacturer_id: 4393, endpoints: [#{ id: 210, profile_id: 50462, device_id: 82 }, #{ id: 212, profile_id: 50462, device_id: 82 }, #{ id: 213, profile_id: 50462, device_id: 82 }, #{ id: 214, profile_id: 50462, device_id: 82 }, #{ id: 216, profile_id: 50462, device_id: 82 }] },
    ],
    model: "KM6839",
    vendor: "Miele",
    description: "Induction hob",

    exposes: [
        e::numeric("zone_count", access::STATE).with_description("Number of available cooking zones").with_value_min(0).with_value_step(1),
        e::numeric("active_zones", access::STATE).with_description("Number of cooking zones currently on").with_value_min(0).with_value_step(1),
        e::numeric("hob_power", access::STATE).with_unit("%").with_description("Average hob power across available zones").with_value_min(0).with_value_max(100).with_value_step(1),
        e::numeric("extractor_demand", access::STATE).with_unit("%").with_description("Extractor demand derived from average and peak zone power").with_value_min(0).with_value_max(100).with_value_step(1),
        e::binary("zone_0_state", access::STATE, "ON", "OFF").with_description("Zone 0 cooking state"),
        e::numeric("zone_0_power", access::STATE).with_description("Zone 0 manual power level; 0 for special automatic modes").with_value_min(0).with_value_max(9).with_value_step(1),
        e::enum_("zone_0_mode", access::STATE, ["off", "normal", "twin_booster_1", "twin_booster_2", "keep_warm", "keep_warm_plus", "tempcontrol_fry_1", "tempcontrol_fry_2", "tempcontrol_fry_3", "tempcontrol_simmer", "unknown"]).with_description("Zone 0 operating mode"),
        e::binary("zone_1_state", access::STATE, "ON", "OFF").with_description("Zone 1 cooking state"),
        e::numeric("zone_1_power", access::STATE).with_description("Zone 1 manual power level; 0 for special automatic modes").with_value_min(0).with_value_max(9).with_value_step(1),
        e::enum_("zone_1_mode", access::STATE, ["off", "normal", "twin_booster_1", "twin_booster_2", "keep_warm", "keep_warm_plus", "tempcontrol_fry_1", "tempcontrol_fry_2", "tempcontrol_fry_3", "tempcontrol_simmer", "unknown"]).with_description("Zone 1 operating mode"),
        e::binary("zone_2_state", access::STATE, "ON", "OFF").with_description("Zone 2 cooking state"),
        e::numeric("zone_2_power", access::STATE).with_description("Zone 2 manual power level; 0 for special automatic modes").with_value_min(0).with_value_max(9).with_value_step(1),
        e::enum_("zone_2_mode", access::STATE, ["off", "normal", "twin_booster_1", "twin_booster_2", "keep_warm", "keep_warm_plus", "tempcontrol_fry_1", "tempcontrol_fry_2", "tempcontrol_fry_3", "tempcontrol_simmer", "unknown"]).with_description("Zone 2 operating mode"),
        e::binary("zone_3_state", access::STATE, "ON", "OFF").with_description("Zone 3 cooking state"),
        e::numeric("zone_3_power", access::STATE).with_description("Zone 3 manual power level; 0 for special automatic modes").with_value_min(0).with_value_max(9).with_value_step(1),
        e::enum_("zone_3_mode", access::STATE, ["off", "normal", "twin_booster_1", "twin_booster_2", "keep_warm", "keep_warm_plus", "tempcontrol_fry_1", "tempcontrol_fry_2", "tempcontrol_fry_3", "tempcontrol_simmer", "unknown"]).with_description("Zone 3 operating mode"),
    ],

    from_zigbee: [local::fz_km6839()],
});
