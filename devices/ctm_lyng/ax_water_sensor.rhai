// CTM Lyng AX_Water_Sensor — AX Water Sensor, water leakage detector
// Port of the zigbee-herdsman-converters definition (src/devices/ctm.ts, "AX_Water_Sensor").

import "local";

device(#{
    zigbee_model: ["AX Water Sensor"],
    model: "AX_Water_Sensor",
    vendor: "CTM Lyng",
    description: "AX Water Sensor, water leakage detector",

    exposes: [
        e::battery(),
        e::battery_low(),
        e::water_leak(),
        e::binary("active_water_leak", access::STATE, true, false).with_description("Indicates whether there is an active water leak"),
    ],

    from_zigbee: [fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3200 } }), fz::ias_enroll(), local::fz_ctm_water_leak_alarm()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::read("ssIasZone", ["iasCieAddr", "zoneState", "zoneId"], #{ endpoint: 1 }),
    ],
});
