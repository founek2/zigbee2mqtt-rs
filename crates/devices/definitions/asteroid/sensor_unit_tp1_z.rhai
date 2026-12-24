// AsteroID Sensor Unit TP1 Z — Temperature and pressure sensor with display
// Port of the zigbee-herdsman-converters definition (src/devices/asteroid.ts, "Sensor Unit TP1 Z").
//
// herdsman's single `m.numeric` with a name, unit and range per endpoint (`temperature_offset`
// on "1", `pressure_offset` on "2") is one `numeric` per endpoint here: the same exposes,
// converters and configure steps.

import "local";

device(#{
    zigbee_model: ["Sensor Unit TP1 Z"],
    model: "Sensor Unit TP1 Z",
    vendor: "AsteroID",
    description: "Temperature and pressure sensor with display",

    // the XDB401 probe's status gets its name, the display and reset entities lose their
    // endpoint; temperature and pressure are unavailable while the probe reports an error
    override_ha_discovery_payload: |payload, options| {
        let payload = local::probe_name(payload, "XDB401");
        let tpl = local::template(payload);
        let property = payload.object_id ?? payload.obj_id ?? "";
        if regex_test(`\bdisplay_1\b`, tpl) || regex_test("(?:^|_)display_1$", property) || payload.name == "Display 1" {
            payload.name = "Display";
        }
        if regex_test(`\breset_pairing_2\b`, tpl) || regex_test("(?:^|_)reset_pairing_2$", property)
            || regex_test("^Reset pairing 2$", payload.name ?? "", "i") {
            payload.name = "Reset pairing";
        }
        local::probe_availability(payload, ["temperature", "pressure", "atmospheric_pressure"])
    },

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]] }),
        temperature(),
        numeric(#{ name: "pressure", cluster: "msPressureMeasurement", attribute: "measuredValue", reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 5 }, description: "The measured liquid pressure", unit: "hPa", scale: 1, access: "STATE_GET", homeassistant: #{ "deviceClass": "pressure" } }),
        binary(#{ name: "sensor_status", cluster: "genBinaryInput", attribute: "presentValue", value_on: ["OK", 1], value_off: ["ERROR", 0], description: "XDB401 connection status", access: "STATE_GET", reporting: #{ min: 1, max: 60, change: 1 }, entity_category: "diagnostic" }),
        numeric(#{ name: "temperature_offset", endpoint_names: ["1"], cluster: "genAnalogOutput", attribute: "presentValue", description: "Temperature offset", unit: "°C", value_min: -10, value_max: 10, value_step: 0.1, precision: 1, entity_category: "config" }),
        numeric(#{ name: "pressure_offset", endpoint_names: ["2"], cluster: "genAnalogOutput", attribute: "presentValue", description: "Pressure offset", unit: "bar", value_min: -0.5, value_max: 0.5, value_step: 0.01, precision: 2, entity_category: "config" }),
        binary(#{ name: "display", cluster: "genBinaryOutput", attribute: "presentValue", value_on: ["ON", 1], value_off: ["OFF", 0], description: "Display on/off", endpoint_name: "1", entity_category: "config" }),
        enum_lookup(#{ name: "reset_pairing", cluster: "genBinaryOutput", attribute: "presentValue", lookup: [["RESET", 1]], description: "Reset Zigbee pairing (device leaves the network)", access: "SET", endpoint_name: "2", entity_category: "config" }),
    ],
});
