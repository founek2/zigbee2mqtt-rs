// Tuya IH012-RT01 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "IH012-RT01").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0202", manufacturer_name: "_TZ3000_mcxw5ehu" },
        #{ model_id: "TS0202", manufacturer_name: "_TZ3000_6ygjfyll" },
        #{ model_id: "TS0202", manufacturer_name: "_TZ3040_6ygjfyll" },
        #{ model_id: "TS0202", manufacturer_name: "_TZ3000_msl6wxk9" },
    ],
    model: "IH012-RT01",
    vendor: "Tuya",
    description: "Motion sensor",
    white_label: [
        #{ vendor: "Tuya", model: "ZMS-102", description: "Motion sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_msl6wxk9" }] },
    ],

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::enum_("sensitivity", access::ALL, ["low", "medium", "high"]).with_description("PIR sensor sensitivity"),
        e::enum_("keep_time", access::ALL, [30, 60, 120]).with_description("PIR keep time in seconds"),
    ],

    from_zigbee: [local::fz_zm35hq_attr(), fz::battery()],
    to_zigbee: [local::tz_zm35hq_attr()],

    extend: [
        quirk_checkin_interval(15000),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "battery_low"] }),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
