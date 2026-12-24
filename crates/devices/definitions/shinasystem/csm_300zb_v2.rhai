// ShinaSystem CSM-300ZB_V2 — SiHAS multipurpose ToF sensor
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "CSM-300ZB_V2").

import "local";
import "csm300";

device(#{
    zigbee_model: ["CSM-300Z"],
    model: "CSM-300ZB_V2",
    vendor: "ShinaSystem",
    description: "SiHAS multipurpose ToF sensor",
    ota: true,

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::enum_("status", access::STATE, ["idle", "in", "out"]).with_description("Currently status"),
        e::numeric("people", access::ALL).with_description("People count").with_value_min(0).with_value_max(100),
        e::enum_("rf_pairing_on", access::SET, ["run"]).with_description("Run RF pairing mode"),
        e::binary("counting_freeze", access::SET, "ON", "OFF").with_description("Counting Freeze ON/OFF, not reporting people value when is ON"),
        e::enum_("tof_init", access::SET, ["initial"]).with_description("ToF sensor initial"),
        e::binary("led_state", access::SET, "enable", "disable").with_description("Indicate LED enable/disable, default : enable"),
        e::binary("rf_state", access::SET, "enable", "disable").with_description("RF function enable/disable, default : disable"),
        e::enum_("transaction_interval", access::SET, ["0ms", "200ms", "400ms", "600ms", "800ms", "1,000ms"]).with_description("Transaction interval, default : 400ms"),
        e::binary("fast_in", access::SET, "enable", "disable").with_description("Fast process enable/disable when people 0 to 1. default : enable"),
        e::binary("fast_out", access::SET, "enable", "disable").with_description("Fast process enable/disable when people 1 to 0. default : enable"),
    ],

    from_zigbee: [
        fz::battery(#{ voltage_to_percentage: #{ min: 3200, max: 4100, v_offset: 1000 } }),
        local::fz_sihas_people_cnt(),
    ],
    to_zigbee: [
        local::tz_sihas_set_people(),
        csm300::tz_csm300_setup(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genAnalogInput", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("genAnalogInput", "presentValue", 1, 600, 0, #{ endpoint: 1 }),
    ],
});
