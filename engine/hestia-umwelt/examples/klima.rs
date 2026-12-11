//! Time series at the center of the core. One sample at each weather key.
use hestia_umwelt::weather::{V4Profile, WEATHER_KEY_TICKS, sample_v4};

fn main() {
    println!(
        "seed,profile,minutes,rain_minutes,longest_dry_minutes,starts,max_duration_minutes,clear,overcast,fog,storm,snow,min_centi_c,max_centi_c"
    );
    for seed in [17845293, 0, 42, 1173910132, 2002797469, 1359269906] {
        for profile in [V4Profile::Temperate, V4Profile::Cold, V4Profile::Desert] {
            let (mut rain, mut longest, mut starts, mut dry, mut wet, mut duration) =
                (0, 0, 0, 0, 0, 0);
            let (mut clear, mut overcast, mut fog, mut storm, mut snow) = (0, 0, 0, 0, 0);
            let (mut low, mut high) = (i32::MAX, i32::MIN);
            for minute in 0..43200 {
                let [cloud, _, rate, mist, _, _, charge, temp] =
                    sample_v4(seed, profile, minute * WEATHER_KEY_TICKS, 3200, 3200)
                        .unwrap()
                        .as_array();
                low = low.min(temp);
                high = high.max(temp);
                if rate > 0 {
                    starts += i32::from(wet == 0);
                    wet += 1;
                    rain += 1;
                    dry = 0;
                    duration = duration.max(wet);
                    snow += i32::from(temp <= 0);
                } else {
                    wet = 0;
                    dry += 1;
                    longest = longest.max(dry);
                }
                clear += i32::from(cloud <= 2000 && rate == 0);
                overcast += i32::from(cloud >= 8000);
                fog += i32::from(mist >= 5000);
                storm += i32::from(charge >= 5000);
            }
            println!(
                "{seed},{profile:?},43200,{rain},{longest},{starts},{duration},{clear},{overcast},{fog},{storm},{snow},{low},{high}"
            );
        }
    }
}
