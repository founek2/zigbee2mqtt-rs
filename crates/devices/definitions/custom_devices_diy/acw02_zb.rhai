// Custom devices (DiY) ACW02-ZB — ACW02 HVAC Thermostat Controller via Zigbee (Router)
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "ACW02-ZB").

device(#{
    zigbee_model: ["acw02-z"],
    model: "ACW02-ZB",
    vendor: "Custom devices (DiY)",
    description: "ACW02 HVAC Thermostat Controller via Zigbee (Router)",
    ota: true,
    endpoints: #{ "default": 1, eco_mode: 2, swing_mode: 3, display: 4, night_mode: 5, purifier: 6, clean_sensor: 7, mute: 8, error_sensor: 9 },
    multi_endpoint: true,

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 16, 31, 1, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "auto", "cool", "heat", "dry", "fan_only"], access::ALL, "Mode of this device").with_running_state(["idle", "heat", "cool", "fan_only"], access::STATE_GET, "The current running state"),
        e::text("error_text", access::STATE_GET).with_description("Error message from AC unit (read-only)"),
        e::binary("ac_error_status", access::STATE_GET, "ON", "OFF").with_description("Error status indicator (read-only)"),
        e::switch_().with_description("Eco mode").with_endpoint("eco_mode"),
        e::switch_().with_description("Swing mode").with_endpoint("swing_mode"),
        e::switch_().with_description("Display control").with_endpoint("display"),
        e::switch_().with_description("Night/sleep mode").with_endpoint("night_mode"),
        e::switch_().with_description("Air purifier/ionizer").with_endpoint("purifier"),
        e::binary("filter_clean_status", access::STATE_GET, "ON", "OFF").with_description("Filter cleaning reminder (read-only)"),
        e::switch_().with_description("Mute beep sounds").with_endpoint("mute"),
    ],

    from_zigbee: [
        #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let data = msg.data;
            let result = #{};
            if "localTemp" in data { result.local_temperature = data.localTemp / 100.0; }
            if "runningMode" in data {
                result.running_state = #{ "0": "idle", "3": "cool", "4": "heat", "7": "fan_only" }[js_text(data.runningMode)] ?? "idle";
            }
            if "systemMode" in data {
                result.system_mode = #{ "0": "off", "1": "auto", "3": "cool", "4": "heat", "7": "fan_only", "8": "dry" }[js_text(data.systemMode)] ?? "off";
            }
            if "occupiedHeatingSetpoint" in data {
                result.occupied_heating_setpoint = data.occupiedHeatingSetpoint / 100.0;
            } else if "occupiedCoolingSetpoint" in data {
                result.occupied_heating_setpoint = data.occupiedCoolingSetpoint / 100.0;
            }
            result
        } },
        #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            if msg.endpoint == 7 && "onOff" in msg.data {
                return #{ filter_clean_status: if msg.data.onOff == 1 { "ON" } else { "OFF" } };
            }
        } },
        #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            if msg.endpoint == 9 && "onOff" in msg.data {
                return #{ ac_error_status: if msg.data.onOff == 1 { "ON" } else { "OFF" } };
            }
        } },
        fz::on_off(),
        #{ cluster: "genBasic", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let desc = msg.data.locationDesc;
            if msg.endpoint == 1 && desc != () {
                let text = "";
                if type_of(desc) == "string" {
                    text = desc;
                } else if type_of(desc) == "array" && desc.len() > 0 {
                    // `String.fromCharCode(...locationDesc.slice(1, 1 + length))`
                    text = buffer::from(desc.extract(1, desc[0])).to_latin1();
                }
                text.trim();
                return #{ error_text: text };
            }
        } },
    ],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_system_mode(), tz::on_off()],

    extend: [
        enum_lookup(#{ name: "fan_mode", cluster: "hvacFanCtrl", attribute: "fanMode", lookup: [["auto", 0], ["low", 1], ["low-med", 2], ["medium", 3], ["med-high", 4], ["high", 5], ["quiet", 6]], description: "Fan speed: Quiet=SILENT, Low=P20, Low-Med=P40, Medium=P60, Med-High=P80, High=P100, Auto=AUTO" }),
        // m.poll: values the device doesn't report. herdsman logs a failure with console.error.
        extend(#{
            options: [e::numeric("acw02_poll_interval", access::SET).with_label("Acw02 poll interval")
                .with_description("Polling interval in seconds for unreportable attributes (default: 60s, -1 to disable)").with_value_min(-1)],
            poll: #{ interval: 60, option: "acw02_poll_interval", actions: [
                zcl::for_endpoints([1], [zcl::attempt([
                    zcl::read("hvacThermostat", ["runningMode"]),
                    zcl::read("hvacFanCtrl", ["fanMode"]),
                    zcl::read("genBasic", ["locationDesc"]),
                ], [zcl::log_error("ACW02 polling failed: {error}")])]),
            ] },
        }),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("hvacFanCtrl", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "systemMode", 1, 300, 1, #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 4 }),
        zcl::bind("genOnOff", #{ endpoint: 5 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 5 }),
        zcl::bind("genOnOff", #{ endpoint: 6 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 6 }),
        zcl::bind("genOnOff", #{ endpoint: 7 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 7 }),
        zcl::bind("genOnOff", #{ endpoint: 8 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 8 }),
        zcl::bind("genOnOff", #{ endpoint: 9 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 9 }),
        zcl::read("hvacThermostat", ["runningMode"], #{ endpoint: 1 }),
        zcl::read("genBasic", ["locationDesc"], #{ endpoint: 1 }),
        zcl::read("hvacFanCtrl", ["fanMode"], #{ endpoint: 1 }),
    ],
});
