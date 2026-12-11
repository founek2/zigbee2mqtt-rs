// Niko 170-33505/170-34605 — Connected socket outlet
// Port of the zigbee-herdsman-converters definition (src/devices/niko.ts, "170-33505/170-34605").

import "local";

device(#{
    zigbee_model: ["Connected socket outlet"],
    model: "170-33505/170-34605",
    vendor: "Niko",
    description: "Connected socket outlet",
    ota: true,

    exposes: [
        e::switch_(),
        e::power().with_access(access::STATE_GET),
        e::current(),
        e::voltage(),
        e::energy().with_access(access::STATE_GET),
        e::child_lock().with_access(access::ALL),
        e::binary("led_enable", access::ALL, true, false).with_description("Enable LED"),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering(), local::fz_outlet_config()],
    to_zigbee: [tz::on_off(), tz::electrical_measurement_power(), tz::currentsummdelivered(), local::tz_outlet_child_lock(), local::tz_led_enable(false)],

    extend: [
        custom_cluster("manuSpecificNikoConfig", 64512, #{ "switchOperationMode": #{ id: 0, type: 48 }, "outletLedColor": #{ id: 256, type: 34 }, "outletChildLock": #{ id: 257, type: 32 }, "ledEnable": #{ id: 260, type: 32 }, "ledState": #{ id: 261, type: 24 }, "ledSyncMode": #{ id: 263, type: 27 } }, #{ manufacturer_code: 4703 }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 1000, #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 100, #{ endpoint: 1 }),
        zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 100, #{ endpoint: 1 }),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 1 }),
        zcl::report("seMetering", "currentSummDelivered", 60, 3600, 1, #{ endpoint: 1 }),
        zcl::read("manuSpecificNikoConfig", ["outletChildLock"], #{ endpoint: 1 }),
        zcl::read("manuSpecificNikoConfig", ["ledEnable"], #{ endpoint: 1 }),
    ],
});
