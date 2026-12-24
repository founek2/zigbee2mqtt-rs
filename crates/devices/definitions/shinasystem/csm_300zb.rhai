// ShinaSystem CSM-300ZB — SiHAS multipurpose sensor
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "CSM-300ZB").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "CSM-300Z", app_version: 1 },
        #{ model_id: "CSM-300Z", app_version: 2 },
        #{ model_id: "CSM-300Z", app_version: 3 },
        #{ model_id: "CSM-300Z", app_version: 4 },
    ],
    model: "CSM-300ZB",
    vendor: "ShinaSystem",
    description: "SiHAS multipurpose sensor",

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::enum_("status", access::STATE, ["idle", "in", "out"]).with_description("Currently status"),
        e::numeric("people", access::ALL).with_description("People count").with_value_min(0).with_value_max(50),
    ],

    from_zigbee: [
        fz::battery(#{ voltage_to_percentage: "3V_2100" }),
        local::fz_sihas_people_cnt(),
    ],
    to_zigbee: [
        local::tz_sihas_set_people(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genAnalogInput", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("genAnalogInput", "presentValue", 1, 600, 0, #{ endpoint: 1 }),
    ],
});
