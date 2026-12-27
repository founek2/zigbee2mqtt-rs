// OWON THS317-ET — Temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "THS317-ET").

fn measurements(endpoint) {
    [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: endpoint }),
        zcl::bind("genPowerCfg", #{ endpoint: endpoint }),
        reporting::temperature(#{ endpoint: endpoint }),
        reporting::battery_voltage(#{ endpoint: endpoint }),
        reporting::battery_percentage_remaining(#{ endpoint: endpoint }),
    ]
}

device(#{
    zigbee_model: ["THS317-ET"],
    model: "THS317-ET",
    vendor: "OWON",
    description: "Temperature sensor",

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::temperature(),
    ],

    from_zigbee: [
        // fzLocal.temperature: 32767 and above is no reading (https://github.com/Koenkk/zigbee2mqtt/issues/15173)
        #{ cluster: "msTemperatureMeasurement", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| if msg.data.measuredValue != () && msg.data.measuredValue < 32767 { fz::temperature().convert(msg, meta) } },
        fz::battery(),
    ],

    configure: [
        zcl::if_device(#{ endpoint: [3] }, measurements(3), measurements(1)),
        zcl::set_power_source("Battery"),
    ],
});
