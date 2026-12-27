// Lidl HG08673 — Silvercrest smart plug with power monitoring (EU, FR)
// Port of the zigbee-herdsman-converters definition (src/devices/lidl.ts, "HG08673").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_j1v25l17" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_ynmowqk2" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_3uimvkn6" },
    ],
    model: "HG08673",
    vendor: "Lidl",
    description: "Silvercrest smart plug with power monitoring (EU, FR)",
    white_label: [
        #{ vendor: "Lidl", model: "HG08673-BS", description: "Silvercrest smart plug with power monitoring (BS)", fingerprint: [#{ manufacturer_name: "_TZ3000_3uimvkn6" }] },
    ],
    ota: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ electrical_measurements: true, power_outage_memory: true, indicator_mode: true, child_lock: true }),
        tuya::electricity_measurement_poll(#{ electrical_measurement: false, metering: true, option_description: "Only the energy value is polled for this device." }),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1, change: 5 }),
        reporting::rms_current(#{ endpoint: 1, change: 50 }),
        reporting::active_power(#{ endpoint: 1, change: 10 }),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
    ],
});
