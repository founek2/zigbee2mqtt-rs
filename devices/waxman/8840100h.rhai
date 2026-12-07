// Waxman 8840100H — leakSMART water sensor v2
// Port of the zigbee-herdsman-converters definition (src/devices/waxman.ts, "8840100H").

// convertAlerts: the alerts of haApplianceEventsAlerts (`aalert`, uint24 each: bits 0-7 the id,
// bits 12-13 the presence, 0 recovered). Alert 0x82 is the low battery, any other present alert
// is reported as water (fail-safe; herdsman also logs it as unrecognised).
fn convert_alerts(aalert) {
    let list = switch type_of(aalert) { "array" => aalert, "i64" => [aalert], _ => [] };
    let water_leak = false;
    let battery_low = false;
    for raw in list {
        if ((raw >> 12) & 0x03) != 0 {
            if (raw & 0xff) == 0x82 { battery_low = true; } else { water_leak = true; }
        }
    }
    #{ water_leak: water_leak, battery_low: battery_low }
}

device(#{
    zigbee_model: ["leakSMART Water Sensor V2"],
    model: "8840100H",
    vendor: "Waxman",
    description: "leakSMART water sensor v2",

    exposes: [
        e::water_leak(),
    ],

    from_zigbee: [#{ cluster: "haApplianceEventsAlerts", types: ["commandAlertsNotification"], convert: |msg, meta| convert_alerts(msg.data.aalert) }, #{ cluster: "haApplianceEventsAlerts", types: ["commandGetAlertsRsp"], convert: |msg, meta| convert_alerts(msg.data.aalert) }],
    to_zigbee: [#{ key: ["water_leak", "battery_low"], convert_get: |key, meta| [zcl::command("haApplianceEventsAlerts", "getAlerts", #{})] }],

    extend: [
        battery(#{ voltage: true, voltage_reporting: true, low_status: true }),
        temperature(),
    ],

    configure: [
        zcl::bind("haApplianceEventsAlerts", #{ endpoint: 1 }),
    ],
});
