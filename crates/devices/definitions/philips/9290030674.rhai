// Philips 9290030674 — Hue motion outdoor sensor
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290030674").

import "local";

device(#{
    zigbee_model: ["SML004"],
    model: "9290030674",
    vendor: "Philips",
    description: "Hue motion outdoor sensor",
    ota: true,

    exposes: [
        e::temperature(),
        e::occupancy(),
        e::battery(),
        e::enum_("motion_sensitivity", access::ALL, ["low", "medium", "high", "very_high", "max"]),
        e::binary("led_indication", access::ALL, true, false).with_description("Blink green LED on motion detection"),
        e::numeric("occupancy_timeout", access::ALL).with_unit("s").with_value_min(0).with_value_max(65535),
    ],

    from_zigbee: [
        fz::battery(),
        fz::occupancy(),
        fz::temperature(),
        fz::occupancy_timeout(),
        local::fz_motion_sensitivity(),
        local::fz_led_indication(),
    ],
    to_zigbee: [
        tz::occupancy_timeout(),
        local::tz_motion_sensitivity(),
        local::tz_led_indication(),
    ],

    extend: [
        local::gen_basic_cluster(),
        local::occupancy_sensing_cluster(),
        illuminance(),
        identify(#{ is_sleepy: true }),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 2 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 2 }),
        zcl::bind("msOccupancySensing", #{ endpoint: 2 }),
        reporting::battery_percentage_remaining(#{ endpoint: 2 }),
        reporting::occupancy(#{ endpoint: 2 }),
        reporting::temperature(#{ endpoint: 2 }),
        zcl::read("msOccupancySensing", ["pirOToUDelay"], #{ endpoint: 2 }),
        zcl::read("msOccupancySensing", ["motionSensitivity"], #{ manufacturer_code: 4107, endpoint: 2 }),
    ],
});
