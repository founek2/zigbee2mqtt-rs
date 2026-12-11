// LiXee ZiPulses (lixee.ts): the multiplier, divisor and unit of the pulse meter

const UNITS = ["kWh", "m3", "ft3", "ccf", "US gl", "IMP gl", "BTUs", "L (litre)", "kPA (jauge)",
               "kPA (absolu)", "kPA (absolu)", "sans unité", "MJ", "kVar"];

fn fz_zipulses() {
    #{ cluster: "seMetering", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let payload = #{};
           if msg.data.multiplier != () { payload.multiplier = msg.data.multiplier; }
           if msg.data.divisor != () { payload.divisor = msg.data.divisor; }
           let unit = msg.data.unitOfMeasure;
           // an unknown unit is undefined in herdsman: not published
           if type_of(unit) == "i64" && unit >= 0 && unit < global::UNITS.len() { payload.unitOfMeasure = global::UNITS[unit]; }
           payload
       } }
}

fn tz_zipulses() {
    #{ key: ["divisor", "multiplier", "unitOfMeasure"],
       convert_set: |key, value, meta| {
           if key == "unitOfMeasure" {
               assert_string(value, "unitOfMeasure");
               let unit = global::UNITS.index_of(value);
               return #{ actions: [zcl::write("seMetering", 768, "enum8", unit), zcl::read("seMetering", [key])],
                         state: #{ unitOfMeasure: value } };
           }
           let state = #{};
           state[key] = value;
           #{ actions: [zcl::write("seMetering", key, "uint24", value)], state: state }
       } }
}
