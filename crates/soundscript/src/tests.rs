use super::*;

const GAME_DIR: &str = "garrysmod";

#[test]
fn parses_values() {
    assert_eq!(parse_volume("VOL_NORM"), Interval::fixed(1.0));
    assert_eq!(parse_volume("0.7,1.0"), Interval::between(0.7, 1.0));
    assert_eq!(parse_pitch("PITCH_NORM"), Interval::fixed(100.0));
    assert_eq!(parse_pitch("95,105"), Interval::between(95.0, 105.0));
    assert_eq!(parse_soundlevel("SNDLVL_GUNFIRE"), Interval::fixed(140.0));
    assert_eq!(parse_soundlevel("SNDLVL_75dB"), Interval::fixed(75.0));
    assert_eq!(parse_soundlevel("80,90"), Interval::between(80.0, 90.0));
    assert_eq!(parse_attenuation("ATTN_NORM"), Some(Interval::fixed(75.0)));
    assert_eq!(parse_attenuation("0.8"), Some(Interval::fixed(75.0)));
    assert_eq!(parse_attenuation("SNDLVL_NORM"), None);
    assert_eq!(parse_channel("CHAN_WEAPON"), 1);
    assert_eq!(parse_channel("CHAN_STATIC"), 6);
    assert_eq!(parse_channel("3"), 3);
    assert_eq!(strip_sound_chars("^)weapons/x.wav"), "weapons/x.wav");
}

#[test]
fn parses_script_text() {
    let src = r#"
"Test.One"
{
	"channel"	"CHAN_BODY"
	"volume"	"0.5,0.75"
	"pitch"		"PITCH_LOW"
	"soundlevel"	"SNDLVL_NORM"
	"rndwave"
	{
		"wave"	"a.wav"
		"wave"	")b.wav"
	}
}
"test.one" { "wave" "dup.wav" }
"Test.Two" { "attenuation" "ATTN_STATIC" "wave" "c.wav" }
"#;
    let mut s = SoundScripts::new();
    assert_eq!(s.add_file_text("x.txt", src, false), 2);
    assert_eq!(s.duplicates, 1);
    let e = s.lookup("TEST.ONE").unwrap();
    assert_eq!(e.channel, 4);
    assert_eq!(e.waves, vec!["a.wav".to_string(), ")b.wav".to_string()]);
    assert_eq!(e.pitch, Interval::fixed(95.0));
    let mut rng = Rng::new(7);
    for _ in 0..50 {
        let r = e.resolve(&mut rng).unwrap();
        assert!(r.volume >= 0.5 && r.volume <= 0.75);
    }
    assert_eq!(s.lookup("Test.Two").unwrap().soundlevel, Interval::fixed(66.0));
    s.add(SoundEntry::new("Test.Two").with_channel(1).with_level(80.0, 80.0).with_wave("z.wav"));
    assert_eq!(s.lookup("test.two").unwrap().waves, vec!["z.wav".to_string()]);
    assert_eq!(s.len(), 2);
    assert!(s.remove("test.one"));
    assert_eq!(s.lookup("Test.Two").unwrap().channel, 1);
}

#[test]
fn loads_stock_game_sounds() {
    if !std::path::Path::new(GAME_DIR).is_dir() {
        return;
    }
    let (s, _vfs, log) = SoundScripts::from_game_dir(GAME_DIR);
    println!("{} entries from {} files, {} duplicates", s.len(), s.files.len(), s.duplicates);
    for l in log.iter().filter(|l| l.contains("missing")) {
        println!("{l}");
    }
    assert!(s.len() > 1000, "{} entries, log {:?}", s.len(), log);
    let pistol = s.lookup("Weapon_Pistol.Single").expect("Weapon_Pistol.Single");
    assert_eq!(pistol.channel, chan::WEAPON as i32);
    assert!(!pistol.waves.is_empty());
    let fall = s.lookup("Player.FallDamage").expect("Player.FallDamage");
    assert!(!fall.waves.is_empty());
    for n in ["Default.ImpactHard", "Concrete.ImpactHard", "SolidMetal.ImpactHard", "Glass.ImpactHard"] {
        assert!(!s.lookup(n).expect(n).waves.is_empty(), "{n}");
    }
    assert_eq!(pistol.soundlevel, Interval::fixed(105.0));
    assert_eq!(pistol.pitch, Interval::between(98.0, 102.0));
    for n in ["Weapon_Pistol.Single", "Player.FallDamage", "Default.ImpactHard", "Concrete.ImpactHard", "Weapon_SMG1.Single", "BaseExplosionEffect.Sound"] {
        if let Some(e) = s.lookup(n) {
            println!("{n}: chan={} vol={:?} pitch={:?} lvl={:?} waves={:?} from {}", e.channel, e.volume, e.pitch, e.soundlevel, e.waves, e.source);
        } else {
            println!("{n}: missing");
        }
    }
}
