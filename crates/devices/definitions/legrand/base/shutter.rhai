// The shutter switches of herdsman-converters' lib/legrand.ts (067776, 067776A), with
// `import "shutter";`.

// legrandOptions: `disableDefaultResponse: true` is herdsman's default for these requests
fn legrand() { #{ manufacturer_code: 0x1021 } }

// shutterCalibrationModes, the NLLV switch's (067776A) or the others' (getApplicableCalibrationModes)
fn calibration_modes(nllv) {
    let modes = [["2", "up_down_stop"], ["3", "temporal"], ["4", "venetian_bso"]];
    if nllv { [["0", "classic_nllv"], ["1", "specific_nllv"]] + modes } else { modes }
}

// eLegrand.getCover(device): the tilt with the venetian (BSO) calibration mode cached
fn cover(device) {
    let cover = e::cover().with_position();
    let mode = if is_dummy_device(device) {
        0
    } else {
        let ep = device.get_endpoint(1);
        js_number(if ep == () { () } else { cluster_attribute_value(ep, "closuresWindowCovering", "calibrationMode") })
    };
    // `calMode ? getFromLookup(calMode, shutterCalibrationModes)?.supportsTilt === true : false`
    if js_truthy(mode) && get_from_lookup(mode, [["0", 0], ["1", 1], ["2", 2], ["3", 3], ["4", 4]]) == 4 {
        cover = cover.with_feature(e::numeric("tilt", access::ALL).with_value_min(0).with_value_max(100).with_value_step(25)
            .with_preset("Closed", 0, "Vertical").with_preset("25 %", 25, "25%").with_preset("50 %", 50, "50%")
            .with_preset("75 %", 75, "75%").with_preset("Open", 100, "Horizontal").with_unit("%")
            .with_description("Tilt percentage of that cover"));
    }
    cover
}

// eLegrand.getCalibrationModes(isNLLVSwitch)
fn calibration_mode_expose(nllv) {
    e::enum_("calibration_mode", access::ALL, calibration_modes(nllv).map(|m| m[1]))
        .with_description("Defines the calibration mode of the switch. (Caution: Changing modes requires a recalibration of the shutter switch!)")
        .with_category("config")
}

// fzLegrand.calibration_mode(isNLLVSwitch)
fn fz_calibration_mode(nllv) {
    #{ cluster: "closuresWindowCovering", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let index = msg.data.calibrationMode;
        if index == () { return (); }
        let modes = calibration_modes(nllv);
        validate_value(`${index}`, modes.map(|m| m[0]));
        let name = ();
        for m in modes { if m[0] == `${index}` { name = m[1]; } }
        #{ calibration_mode: name }
    } }
}

// tzLegrand.calibration_mode(isNLLVSwitch): no state, the device reports the mode
fn tz_calibration_mode(nllv) {
    #{ key: ["calibration_mode"],
       convert_set: |key, value, meta| {
           let modes = calibration_modes(nllv);
           validate_value(value, modes.map(|m| m[1]));
           let index = 0;
           for m in modes { if m[1] == value { index = parse_int(m[0]); } }
           [zcl::write("closuresWindowCovering", [["calibrationMode", index]], legrand())]
       },
       convert_get: |key, meta| [zcl::read("closuresWindowCovering", ["calibrationMode"], legrand())] }
}

// fzLegrand.command_cover: the moving state the switch reports (0 open, 100 closed, else stop)
fn fz_command_cover() {
    #{ cluster: "closuresWindowCovering", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let payload = #{};
        let moving = msg.data.tuyaMovingState;
        if moving != () {
            if already_processed(msg, meta) { return (); }
            let action = if moving == 0 { "OPEN" } else if moving == 100 { "CLOSE" } else if moving >= 1 && moving < 100 { "STOP" } else { () };
            if action != () {
                payload.action = postfix_with_endpoint_name(action, msg, meta);
                add_action_group(payload, msg);
            }
        }
        payload
    } }
}

// fzLegrand.cover_moving_state: the target position (100 - tuyaMovingState) against the current
fn fz_cover_moving_state() {
    #{ cluster: "closuresWindowCovering", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        if msg.data.tuyaMovingState == () {
            // a position-only report doesn't mean the cover stopped: keep the direction
            return if meta.state.moving == true { #{ state: meta.state.state } } else { () };
        }
        let target = 100 - msg.data.tuyaMovingState;
        let lift = msg.data.currentPositionLiftPercentage;
        if lift != () {
            let current = 100 - lift;
            // the state is set by fz.cover_position_tilt
            if abs(target - current) <= 1 { return #{ action: "stopped", moving: false }; }
            let direction = if target > current { "opening" } else { "closing" };
            return #{ state: direction, action: direction, moving: true };
        }
        // `Number(meta.state?.position)`: NaN without a position
        let position = meta.state.position;
        let current = if position == () { () } else { js_number(position) };
        if current != () && !(type_of(current) == "f64" && current.is_nan()) {
            if abs(target - current) <= 1 {
                return #{ state: if current > 0 { "OPEN" } else { "CLOSE" }, action: "stopped", moving: false };
            }
            let direction = if target > current { "opening" } else { "closing" };
            return #{ state: direction, action: direction, moving: true };
        }
        #{ state: "opening", action: "moving", moving: true }
    } }
}

// tzLegrand.cover_state_with_moving: tz.cover_state with the optimistic moving state
fn tz_cover_state_with_moving() {
    #{ key: ["state"],
       convert_set: |key, value, meta| {
           let result = tz::cover_state().convert_set(key, value, meta);
           let state = result.state ?? #{};
           let command = value.to_lower();
           if command == "open" {
               state.state = "opening"; state.action = "opening"; state.moving = true;
           } else if command == "close" {
               state.state = "closing"; state.action = "closing"; state.moving = true;
           } else if command == "stop" {
               let position = meta.state.position;
               state.state = if position != () && position <= 0 { "CLOSE" } else { "OPEN" };
               state.action = "stopped"; state.moving = false;
           } else {
               return result;
           }
           result.state = state;
           result
       } }
}

// tzLegrand.cover_position_with_moving: tz.cover_position_tilt with the optimistic moving state
fn tz_cover_position_with_moving() {
    #{ key: ["position", "tilt"],
       convert_set: |key, value, meta| {
           let result = tz::cover_position_tilt().convert_set(key, value, meta);
           let state = result.state ?? #{};
           let current = meta.state.position;
           if key == "position" && current != () {
               let action = if value > current { "opening" } else if value < current { "closing" } else { "stopped" };
               state.state = if action == "opening" || action == "closing" { action } else if value > 0 { "OPEN" } else { "CLOSE" };
               state.action = action;
               state.moving = action != "stopped";
           } else {
               state.state = "opening"; state.action = "moving"; state.moving = true;
           }
           result.state = state;
           result
       },
       convert_get: |key, meta| tz::cover_position_tilt().convert_get(key, meta) }
}

// tzLegrand.cover_moving
fn tz_cover_moving() {
    #{ key: ["moving"],
       convert_get: |key, meta| [zcl::read("closuresWindowCovering", ["currentPositionLiftPercentage", "tuyaMovingState"])] }
}

// The configure of both: lift and tilt reportings, the tilt's only where supported
fn configure() {
    [
        zcl::bind("genBinaryInput", #{ endpoint: 1 }),
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 120, 1, legrand() + #{ endpoint: 1 }),
        zcl::ignore_status([zcl::report("closuresWindowCovering", "currentPositionTiltPercentage", 1, 120, 1, legrand() + #{ endpoint: 1 })], ["UNSUPPORTED_ATTRIBUTE"]),
    ]
}
