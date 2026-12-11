//! `tuya::weather_forecast(#{ include_current_weather, number_of_forecast_days,
//! correct_for_negative_values, weather_condition_map: #{ name: number } })`
//! (`tuya.modernExtend.tuyaWeatherForecast(args)`).

use rhai::{FuncRegistration, Map, Module};

use crate::script::RhaiResult;
use crate::script::convert::{flag, opt_int, to_json};
use crate::vendors::tuya::{M8PRO_WEATHER_CONDITIONS, WeatherArgs, weather_forecast};

pub(super) fn register(m: &mut Module) {
    FuncRegistration::new("weather_forecast")
        .set_into_module(m, || args(&Map::new()).map(weather_forecast));
    FuncRegistration::new("weather_forecast")
        .set_into_module(m, |a: Map| args(&a).map(weather_forecast));
}

fn args(a: &Map) -> RhaiResult<WeatherArgs> {
    let conditions = match a
        .get("weather_condition_map")
        .and_then(rhai::Dynamic::read_lock::<Map>)
    {
        Some(map) => map
            .iter()
            .map(|(k, v)| (k.to_string(), to_json(v)))
            .collect(),
        None => M8PRO_WEATHER_CONDITIONS
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).into()))
            .collect(),
    };
    Ok(WeatherArgs {
        include_current: flag(a, "include_current_weather", true),
        days: opt_int(a, "number_of_forecast_days", "tuya::weather_forecast")?.unwrap_or(3),
        correct_negative: flag(a, "correct_for_negative_values", false),
        conditions,
    })
}
