// PLAID SYSTEMS PS-SPRZMS-SLP3 — Spruce temperature and moisture sensor
// Port of the zigbee-herdsman-converters definition (src/devices/plaid.ts, "PS-SPRZMS-SLP3").

device(#{
    zigbee_model: ["PS-SPRZMS-SLP3"],
    fingerprint: [
        #{ model_id: "PS-SPRZMS-SLP3", manufacturer_name: "PLAID SYSTEMS" },
    ],
    model: "PS-SPRZMS-SLP3",
    vendor: "PLAID SYSTEMS",
    description: "Spruce temperature and moisture sensor",

    exposes: [
        e::humidity(),
        e::temperature(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::temperature(), fz::humidity(), #{ cluster: "genPowerCfg", types: ["readResponse", "attributeReport"],
           // the battery by the definition's meta.battery.voltageToPercentage (2500..3000 mV)
           convert: |msg, meta| {
               let result = #{};
               let v = msg.data.mainsVoltage;
               if v != () {
                   result.voltage = v;
                   result.battery = battery_voltage_to_percentage(v, 2500, 3000);
               }
               result
           } }],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("msRelativeHumidity", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::set_power_source("Battery"),
    ],
});
