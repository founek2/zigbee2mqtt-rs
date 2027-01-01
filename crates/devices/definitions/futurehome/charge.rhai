// Futurehome Charge — Futurehome Charge (EV Charger)
// Port of the zigbee-herdsman-converters definition (src/devices/futurehome.ts, "Charge"),
// with its local extends chargingCommand, forceUnlock, sessionEnergyDuration and
// chargerSessionTimings.

const FUTUREHOME_AS = 4925;

// futurehomeExtend.chargingCommand: start / stop / pause through haApplianceControl
// executionOfCommand, then a signalState whose failure is ignored
fn charging_command() {
    let lookup = #{ start: 1, stop: 2, pause: 3 };
    extend(#{
        to_zigbee: [#{
            key: ["charging_start", "charging_stop", "charging_pause"],
            convert_set: |key, value, meta| {
                let action = key.sub_string(9);
                [
                    zcl::command("haApplianceControl", "executionOfCommand", #{ commandId: lookup[action] }),
                    zcl::optional(zcl::command("haApplianceControl", "signalState", #{})),
                ]
            },
            convert_get: |key, meta| [zcl::command("haApplianceControl", "signalState", #{})],
        }],
        exposes: [
            e::enum_("charging_start", access::SET, ["start"]).with_label("Start charging")
                .with_description("Press to start charging").with_homeassistant(#{ icon: "mdi:arrow-right-drop-circle" }),
            e::enum_("charging_stop", access::SET, ["stop"]).with_label("Stop charging")
                .with_description("Press to stop charging").with_homeassistant(#{ icon: "mdi:stop-circle" }),
            e::enum_("charging_pause", access::SET, ["pause"]).with_label("Pause charging")
                .with_description("Press to pause charging").with_homeassistant(#{ icon: "mdi:pause-circle" }),
        ],
    })
}

// futurehomeExtend.forceUnlock: tz.lock limited to UNLOCK
fn force_unlock() {
    extend(#{
        to_zigbee: [#{
            key: ["state"],
            convert_set: |key, value, meta| {
                let state = if type_of(value) == "string" { value.to_upper() } else { () };
                if type_of(value) == "map" && value.state != () && value.state != false && value.state != "" && value.state != 0 {
                    state = if type_of(value.state) == "string" { value.state.to_upper() } else { () };
                }
                if state != "UNLOCK" {
                    throw `'${if state == () { "null" } else { state }}' not allowed, choose between: UNLOCK`;
                }
                [zcl::command("closuresDoorLock", "unlockDoor", #{ pincodevalue: [] })]
            },
            convert_get: |key, meta| [zcl::read("closuresDoorLock", ["lockState"])],
        }],
        exposes: [
            e::enum_("state", access::ALL, ["UNLOCK"]).with_property("state").with_label("Force plug to unlock")
                .with_description("Try this if the plug is locked in the charger after charging is completed."),
        ],
    })
}

// `a - b` of JavaScript where either may be undefined (NaN, published as null)
fn js_minus(a, b) {
    if a == () || b == () { 0.0 / 0.0 } else { a - b }
}

// futurehomeExtend.sessionEnergyDuration: the session's energy and duration, the missing values
// taken from the state (the end time under herdsman's key `charing_session_end_time`)
fn session_energy_duration() {
    let reporting = |attribute, min| zcl::setup_reporting(#{ cluster: "haApplianceControl", attribute: attribute,
        config: #{ min: min, max: "1_HOUR", change: 1 }, access: "STATE" });
    extend(#{
        from_zigbee: [#{
            cluster: "haApplianceControl",
            types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let d = msg.data;
                let start = if d.energyMeterStart != () { d.energyMeterStart / 1000.0 } else { meta.state.energy_meter_start };
                let now = if d.energyMeterNow != () { d.energyMeterNow / 1000.0 } else { meta.state.energy_meter_now };
                let start_time = if d.chargingSessionStartTime != () { d.chargingSessionStartTime } else { meta.state.charging_session_start_time };
                let end_time = if d.chargingSessionEndTime != () { d.chargingSessionEndTime } else { meta.state.charing_session_end_time };
                let result = #{};
                // undefined values are left out of the published payload
                if start != () { result.energy_meter_start = start; }
                if now != () { result.energy_meter_now = now; }
                if start_time != () { result.charging_session_start_time = start_time; }
                if end_time != () { result.charing_session_end_time = end_time; }
                result.session_energy = precision_round(js_minus(now, start), 3);
                result.charging_duration = js_minus(end_time, start_time);
                result
            },
        }],
        exposes: [
            e::numeric("session_energy", access::STATE).with_label("Session energy")
                .with_description("For ongoining or last session as reported by the charger.").with_unit("kWh"),
            e::numeric("energy_meter_start", access::STATE).with_description("Energy reading at the start of the session.").with_unit("kWh"),
            e::numeric("energy_meter_now", access::STATE).with_description("Current or final energy reading of the session.").with_unit("kWh"),
            e::numeric("charging_duration", access::STATE)
                .with_description("Duration of the active or most recent charging session, measured from charge start to cable disconnect.")
                .with_unit("s").with_homeassistant(#{ deviceClass: "duration" }),
        ],
        configure: [
            reporting.call("energyMeterStart", "1_MINUTE"),
            reporting.call("energyMeterNow", "5_SECONDS"),
            reporting.call("chargingSessionStartTime", "1_MINUTE"),
            reporting.call("chargingSessionEndTime", "5_SECONDS"),
        ],
    })
}

// futurehomeExtend.chargerSessionTimings: when charging and the plug connection started / ended,
// from the status changes (local time with its offset)
fn charger_session_timings() {
    extend(#{
        from_zigbee: [#{
            cluster: "haApplianceControl",
            types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let result = #{};
                let status = msg.data.status;
                if status == () { return result; }
                let now = date_local_iso();
                let was_charging = meta.state.is_charging ?? false;
                let was_plug_connected = meta.state.is_plug_connected ?? false;
                let is_charging = status == 2;
                let is_plug_connected = status != 0;
                if is_charging && !was_charging {
                    result.charging_start_datetime = now;
                    result.charging_end_datetime = ();
                }
                if !is_charging && was_charging { result.charging_end_datetime = now; }
                if is_plug_connected && !was_plug_connected {
                    result.connected_start_datetime = now;
                    result.connected_end_datetime = ();
                }
                if !is_plug_connected && was_plug_connected { result.connected_end_datetime = now; }
                result.is_charging = is_charging;
                result.is_plug_connected = is_plug_connected;
                result
            },
        }],
        exposes: [
            e::binary("is_charging", access::STATE, true, false).with_description("Indicates if an active charging session is ongoing.")
                .with_homeassistant(#{ deviceClass: "battery_charging" }),
            e::text("charging_start_datetime", access::STATE).with_description("Date and time when charging started."),
            e::text("charging_end_datetime", access::STATE).with_description("Date and time when charging ended."),
            e::binary("is_plug_connected", access::STATE, true, false).with_description("Indicates if the plug is connected.")
                .with_homeassistant(#{ deviceClass: "plug" }),
            e::text("connected_start_datetime", access::STATE).with_description("Date and time when charger was connected."),
            e::text("connected_end_datetime", access::STATE).with_description("Date and time when charger was disconnected."),
        ],
    })
}

device(#{
    zigbee_model: ["Charge"],
    model: "Charge",
    vendor: "Futurehome",
    description: "Futurehome Charge (EV Charger)",
    version: "0.0.1",

    extend: [
        custom_cluster("haApplianceControl", 27, #{
            chargingSessionStartTime: #{ id: 0xef01, type: "uint32", manufacturer_code: FUTUREHOME_AS },
            chargingSessionEndTime: #{ id: 0xef02, type: "uint32", manufacturer_code: FUTUREHOME_AS },
            energyMeterStart: #{ id: 0xef03, type: "uint32", manufacturer_code: FUTUREHOME_AS },
            energyMeterNow: #{ id: 0xef04, type: "uint32", manufacturer_code: FUTUREHOME_AS },
            status: #{ id: 0xef09, type: "uint8", manufacturer_code: FUTUREHOME_AS, write: true },
            autoCharge: #{ id: 0xef0c, type: "uint8", manufacturer_code: FUTUREHOME_AS, write: true },
        }),
        enum_lookup(#{ name: "status", cluster: "haApplianceControl", attribute: "status", description: "Status",
            lookup: [["plugged_out", 0], ["off", 1], ["plugged_in_charging", 2], ["plugged_in_paused", 3], ["plugged_in", 4], ["stopped", 5]],
            access: "STATE_GET", reporting: #{ min: "5_SECONDS", max: "1_HOUR", change: 1 }, manufacturer_code: FUTUREHOME_AS }),
        charging_command(),
        numeric(#{ name: "setpoint_charging_current", cluster: "genAnalogOutput", attribute: "presentValue",
            description: "Setpoint charging current", unit: "A", access: "ALL", value_min: 6, value_max: 32, value_step: 1,
            reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 1 }, homeassistant: #{ icon: "mdi:target" },
            manufacturer_code: FUTUREHOME_AS }),
        binary(#{ name: "auto_charge", cluster: "haApplianceControl", attribute: "autoCharge",
            description: "Automatically start charging when a car is connected.", value_off: ["OFF", 0], value_on: ["ON", 1],
            entity_category: "config", homeassistant: #{ icon: "mdi:flash-auto" }, manufacturer_code: FUTUREHOME_AS }),
        binary(#{ name: "plug_locked_permanently", label: "Plug locked when not charging", cluster: "closuresDoorLock",
            attribute: "operatingMode", value_off: ["UNLOCK", 0], value_on: ["LOCK", 2],
            description: "Permanently lock plug (cable) when not charging.", homeassistant: #{ icon: "mdi:ev-plug-type2" },
            manufacturer_code: FUTUREHOME_AS }),
        force_unlock(),
        numeric(#{ name: "charging_current_limit", cluster: "genAnalogOutput", attribute: "maxPresentValue",
            description: "Maximum charging current.", unit: "A", access: "ALL", value_min: 6, value_max: 32, value_step: 1,
            entity_category: "config", manufacturer_code: FUTUREHOME_AS }),
        session_energy_duration(),
        numeric(#{ name: "power", cluster: "haElectricalMeasurement", attribute: "totalActivePower", description: "Power",
            unit: "W", access: "STATE_GET", reporting: #{ min: 5, max: "1_HOUR", change: 1 } }),
        electricity_meter(#{ energy: #{ divisor: 1000, multiplier: 1, min: "1_MINUTE", change: 1 },
            voltage: #{ min: "1_MINUTE", change: 1 }, power: false, three_phase: true }),
        charger_session_timings(),
        binary(#{ name: "plug_lock_state", cluster: "closuresDoorLock", attribute: "lockState",
            description: "Plug (cable) lock state", access: "STATE_GET", value_off: [true, 1], value_on: [false, 2],
            homeassistant: #{ icon: "mdi:lock", name: "Plug lock state", deviceClass: "lock" } }),
    ],
});
