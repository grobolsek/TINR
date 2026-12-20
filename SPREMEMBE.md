# Pregled sprememb (od commita `3.0`)

Ta dokument razloži vse, kar je bilo dodano po zadnjem commitu `3.0`:
slike iz atlasa, zrcaljenje, sulico v roki, ločitev igralca na komponente,
sovražnika, življenja, sunek s sulico in točke.

Najprej je opisana celota (kaj je novo in kako se deli povezujejo), nato vsaka
datoteka posebej, na koncu pa vsaka funkcija vrstico po vrstici. Za podatkovne
datoteke (YAML) je podroben opis vsakega polja še v `game/data/README.md`.

---

## 1. Celota v enem pogledu

### Kaj je novo

| Področje | Kaj zdaj obstaja |
|---|---|
| Slike | `Sprite` lahko namesto lika riše sliko iz **atlasa** (ena PNG slika + YAML, ki poimenuje dele). Napačno ime slike se javi ob zagonu, z datoteko in vrstico. |
| Risanje | Slika se lahko **zrcali** (`flip_x`) in **zamakne** (`offset`). Platforma riše tudi **besedilo** v kotu (HUD). |
| Liki | Igralec ni več en velik `Player`, ampak več komponent: `Runner` (tek, skok), `Facing` (smer pogleda), `Hand` (roka), `Health` (življenja) in oznaka `Player`. Sovražnik ima iste komponente in oznako `Enemy`. |
| Orožje | Sulica je **otrok** lika. Vsak tik se postavi v roko, se obrne z likom in ob levem kliku **sune** naprej in nazaj. |
| Pravila | Sulica med sunkom vzame `damage` življenj. Pri 0 lik izgine. Uboj sovražnika da **1 točko**, ki je izpisana zgoraj levo. |
| Vhod | Tipka za hitboxe je zdaj **akcija** `toggle_hitboxes` v `input.yaml` (tipka 0). |

### Kako se deli povezujejo

Vsaka puščica je klic, dogodek ali podatek, ki ga en del zapiše, drugi pa
prebere.

**Ob zagonu (in ob vročem ponovnem nalaganju):**
```
atlases/chars.yaml ─► atlas() ─► Atlases (vir)       engine/src/graphics/atlas.rs
prefabs/*.yaml ─────► prefab() ─► check_sprite()     ali Sprite kaže na obstoječo sliko?
levels/room.yaml ───► level() ──► check_sprite()     tudi Sprite, ki ga spremeni stopnja
                      vse to kliče check_all()       engine/src/scene/level.rs
```

**Vsak tik (fiksni korak igre, 60 na sekundo), faza `Decide`:**
```
tipke ─► ActionState ─► player_intent (engine) ─► Intent.dir    smer, kamor lik hoče
                                               └► dogodki "Input.jump", "Input.attack"

Intent ─► move_runner     ─► Velocity          tek, skok, hiter padec
Intent ─► turn_to_intent  ─► Facing            kam lik gleda
Facing ─► face_sprite     ─► Sprite.flip_x     zrcaljena slika lika
Hand + Facing ─► hold_weapon ─► Transform orožja   sulica v roki (+ sunek)

"Input.jump"   ─► buffer_jump  ─► Runner.jump_left
"Input.attack" ─► start_attack ─► Weapon.thrust_left
```

**Ko se dve telesi začneta dotikati (faza fizike):**
```
"Hit" ─► weapon_hits ─► Health.hp -= damage
                     └► pri hp <= 0: dogodek "Killed" ─► count_kill ─► Score.points += 1
                                     in despawn (lik + njegova sulica)
```

**Vsak okvir (frame), risanje:**
```
Score ─► show_score ─► Hud.lines
draw_sprites (Sprite + Atlases ─► slike)  ─►  draw_hitboxes  ─►  draw_hud (Hud.lines)
```

### Zakaj je razdeljeno tako

- **Engine ne pozna igre.** Engine ve za `Sprite`, `Atlases` in `Hud`, ne ve
  pa nič o sulicah in točkah. To je v `game/src/lib.rs`. Platforma
  (`platform/src/lib.rs`) je edini del, ki pozna Macroquad, in riše samo
  tisto, kar engine opiše.
- **Kompozicija namesto dedovanja (pravilo R1).** Ni razreda "lik", iz katerega
  bi izpeljali igralca in sovražnika. Lik je skupek komponent, sistemi pa
  delujejo na vsem, kar ima prave komponente. `hold_weapon` na primer dela za
  vsakogar, ki ima `Hand` in `Facing`.
- **Podatki namesto kode (R2).** Hitrosti, velikosti, slike, škoda in razpored
  so v YAML. Kodo spreminjaš samo za nova pravila.
- **Napake ob nalaganju (R7).** Tipkarska napaka v imenu slike ali komponente se
  javi ob zagonu z `datoteka:vrstica`, ne šele, ko igra pride do tja.

---

## 2. Datoteke

### Engine

| Datoteka | Status | Kaj dela |
|---|---|---|
| `engine/src/graphics/atlas.rs` | **nova** | Prebere atlas (YAML + velikost PNG), hrani prevedene atlase in preveri `Sprite`, ki kaže na sliko. |
| `engine/src/graphics/hud.rs` | **nova** | Vir `Hud`: vrstice besedila, ki jih platforma izpiše zgoraj levo. |
| `engine/src/graphics/sprite.rs` | spremenjena | `Sprite` ima nova polja `atlas`, `region`, `flip_x`, `offset`. `RenderPlugin` ustvari vira `Atlases` in `Hud`. |
| `engine/src/graphics/mod.rs` | spremenjena | Prijavi modula `atlas` in `hud`. |
| `engine/src/graphics/debug.rs` | spremenjena | Samo komentar: hitboxe zdaj preklaplja akcija `toggle_hitboxes`. |
| `engine/src/scene/level.rs` | spremenjena | `check_all` preveri še atlase in slike. `level()` preveri `Sprite`, ki ga spremeni stopnja. |
| `engine/src/scene/prefab.rs` | spremenjena | `merged_over` je zdaj `pub(crate)`, da ga lahko uporabi `level.rs`. |
| `engine/src/assets/reload.rs` | spremenjena | Ob vročem nalaganju zgradi atlase na novo. Če nove datoteke vsebujejo napako, vrne stare. |
| `engine/src/input/actions.rs` | spremenjena | Nova metoda `InputBindings::just_pressed`, za tipke, ki morajo delovati vsak okvir (tudi med pavzo). |
| `engine/src/lib.rs` | spremenjena | `Hud` je v `prelude`. |

### Platforma

| Datoteka | Status | Kaj dela |
|---|---|---|
| `platform/src/lib.rs` | spremenjena | Riše slike iz atlasa (`picture`, `draw_picture`), upošteva `offset` in `flip_x`, riše HUD (`draw_hud`), hitboxe preklaplja z akcijo. |

### Igra

| Datoteka | Status | Kaj dela |
|---|---|---|
| `game/src/lib.rs` | spremenjena | Komponente `Player`, `Enemy`, `Runner`, `Facing`, `Hand`, `Weapon`, `Health`, vir `Score` ter vsi sistemi in odzivi na dogodke iz poglavja 1. |
| `game/data/atlases/atlas.png` | **nova** | Slika 192 × 320: liki (rdeči, modri) po vrsticah in orožja v zadnji vrstici. |
| `game/data/atlases/chars.yaml` | **nova** | Imena in položaji delov slike (`red_idle_0: [0, 0, 32, 32]` …). |
| `game/data/animations/atlas.yaml` | **nova** | Zapiski za kasneje: okvirji animacij, položaji rok, koti orožja. **Igra je še ne bere.** |
| `game/data/prefabs/characters/base.yaml` | **nova** | Kar ima vsak lik. Igralec in sovražniki ga razširijo (`extends`). |
| `game/data/prefabs/player.yaml` | spremenjena | Samo še to, kar je igralčevo. |
| `game/data/prefabs/enemies/red.yaml` | **nova** | Rdeči sovražnik. |
| `game/data/prefabs/items/spear.yaml` | **nova** | Sulica: slika, `Weapon`, trkalnik (senzor). |
| `game/data/levels/room.yaml` | spremenjena | Dodan sovražnik. |
| `game/data/input.yaml` | spremenjena | Akciji `attack` (levi klik) in `toggle_hitboxes` (0). Akcija `drag` je odstranjena. |
| `game/data/README.md` | **nova** | Priročnik za vse YAML datoteke in komponente. |

### Testi

| Datoteka | Sprememba |
|---|---|
| `engine/tests/data.rs` | Pričakovani seznam polj `Sprite` ima še `atlas`, `region`, `flip_x`, `offset`. |
| `game/tests/demo.rs` | `PLAYER_SIZE` je 32 × 64, preverjenih datotek je 15, stopnja ustvari 8 entitet. |

---

## 3. Engine, funkcija po funkciji

### 3.1 `engine/src/graphics/atlas.rs`

Atlas je ena slika z veliko manjšimi slikami (liki, orožja) in YAML datoteka,
ki pove, kje je katera:

```yaml
image: atlas.png
regions:
  red_idle_0: [0, 0, 32, 32]   # x, y, širina, višina v pikslih
```

Engine slike **ne dekodira**; to dela platforma. Engine prebere samo njeno
velikost, da lahko preveri, ali so vsi deli znotraj slike.

#### `struct Region`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(from = "[u32; 4]")]            // iz YAML se prebere kot seznam štirih števil …
pub struct Region {
    pub x: u32,                        // … ki postanejo x, y, w, h
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl From<[u32; 4]> for Region {       // to serde uporabi zaradi `from = "[u32; 4]"`
    fn from([x, y, w, h]: [u32; 4]) -> Self {
        Self { x, y, w, h }            // razstavi seznam in sestavi Region
    }
}
```
- `u32`, ker piksli niso negativni.
- `Copy`, ker so to samo štiri števila; kopija je cenejša od reference.
- Ne imenuje se `Rect`, ker ima Macroquad svoj `Rect` in bi se imeni v
  platformi tepli.

#### `struct Atlas` in `struct Atlases`

```rust
pub struct Atlas {
    pub image: String,                 // ime slike, kot je v YAML ("atlas.png")
    pub path: Option<PathBuf>,         // pot na disku; None pri podatkih samo v pomnilniku (testi)
    pub size: Option<(u32, u32)>,      // širina in višina iz glave PNG
    pub regions: HashMap<String, Region>,  // ime dela -> položaj
}

#[derive(Resource, Default)]
pub struct Atlases {
    pub compiled: HashMap<String, Arc<Atlas>>,  // "chars" -> prevedeni atlases/chars.yaml
}
```
- `Atlases` je **vir** (en sam za cel svet), ki ga ustvari `RenderPlugin`.
- `Arc` pomeni, da si atlas lahko deli več delov kode, ne da bi ga kopirali.

#### `fn atlas(world, key) -> Result<Arc<Atlas>, DataError>`

Vrne prevedeni atlas. Prvič ga prebere in prevede, potem ga vrača iz
predpomnilnika. Enak vzorec kot `prefab()` za prefabe.

```rust
pub fn atlas(world: &mut World, key: &str) -> Result<Arc<Atlas>, DataError> {
    if let Some(atlas) = world.resource::<Atlases>().compiled.get(key) {
        return Ok(atlas.clone());                    // že preveden: vrni kopijo Arc (poceni)
    }
    let mut assets = world.resource_mut::<Assets>();
    let data = assets.load(&format!("atlases/{key}"))?;   // preberi in razčleni YAML; napaka -> `?` jo vrne
    let folder = assets.root.as_ref().map(|root| {        // mapa s sliko, če podatki so na disku
        let file = root.join("atlases").join(key);        //   game/data/atlases/chars
        file.parent().map(Path::to_path_buf).unwrap_or(file)  //   -> game/data/atlases
    });
    let atlas = Arc::new(compile(folder.as_deref(), &data)?);  // prevedi (glej spodaj)
    world.resource_mut::<Atlases>().compiled.insert(key.to_string(), atlas.clone());  // shrani
    Ok(atlas)
}
```
- Slika se išče **ob YAML datoteki**: `atlases/ui/icons.yaml` z
  `image: icons.png` pomeni `atlases/ui/icons.png`.
- `assets.root` je `None`, ko test doda podatke samo v pomnilnik. Takrat se
  slika ne bere.

#### `fn compile(folder, data) -> Result<Atlas, DataError>`

Iz drevesa YAML naredi `Atlas` in preveri vse, kar se da.

```rust
fn compile(folder: Option<&Path>, data: &Data) -> Result<Atlas, DataError> {
    data.map_of("atlas", &KEYS)?;        // dovoljena sta le ključa image in regions; drugo je napaka z vrstico

    let image = data.get("image").ok_or_else(|| DataError::new(&data.loc, "'image' is missing"))?;
    let image_loc = &image.loc;          // vrstica, kjer piše image: (za kasnejše napake)
    let image = image.str("image")?.to_string();   // mora biti besedilo

    let list = data.get("regions").ok_or_else(|| DataError::new(&data.loc, "'regions' is missing"))?;
    let mut regions = HashMap::new();
    let mut lines = Vec::new();          // (ime, vrstica): da lahko napako o velikosti javimo pri pravem delu
    for (k, v) in list.map("regions")? { // vsak par ime: [x, y, w, h]
        let region: Region = from_data(v)?;          // serde: [x, y, w, h] -> Region (napačna dolžina = napaka)
        regions.insert(k.name.clone(), region);
        lines.push((k.name.clone(), v.loc.clone()));
    }

    let path = folder.map(|f| f.join(&image));       // celotna pot do slike
    let size = match &path {
        Some(path) => Some(png_size(path).map_err(|msg| DataError::new(image_loc, msg))?),  // napaka pri vrstici image:
        None => None,                                // brez diska: velikost ni znana
    };

    if let Some((width, height)) = size {            // samo če velikost poznamo
        for (name, loc) in &lines {
            let Region { x, y, w, h } = regions[name];
            if x + w > width || y + h > height {     // del sega čez rob slike
                let msg = format!(
                    "region '{name}' [{x}, {y}, {w}, {h}] is outside {image} ({width}x{height})"
                );
                return Err(DataError::new(loc, msg));   // javi pri vrstici tega dela
            }
        }
    }

    Ok(Atlas { image, path, size, regions })
}
```

#### `fn check_sprite(world, sprite) -> Result<(), DataError>`

Preveri podatke enega `Sprite` (tako, kot so zapisani v prefabu, združeni z
očetovim prefabom).

```rust
pub fn check_sprite(world: &mut World, sprite: &Data) -> Result<(), DataError> {
    let (atlas_data, region_data) = match (sprite.get("atlas"), sprite.get("region")) {
        (None, None) => return Ok(()),               // ni slike: riše se lik, ni česa preverjati
        (Some(a), Some(r)) => (a, r),                // oba sta: preveri ju
        (Some(a), None) => return Err(DataError::new(&a.loc, "'atlas' needs a 'region' too")),
        (None, Some(r)) => return Err(DataError::new(&r.loc, "'region' needs an 'atlas' too")),
    };
    let key = atlas_data.str("atlas")?;
    let region = region_data.str("region")?;
    let atlas = atlas(world, key).map_err(|e| e.at(&atlas_data.loc))?;
        // če datoteke atlasa ni, napaka dobi vrstico "atlas:" v prefabu;
        // napaka znotraj atlasa obdrži svojo vrstico (e.at doda vrstico le, če je še nima)
    if !atlas.regions.contains_key(region) {
        let mut names: Vec<&str> = atlas.regions.keys().map(String::as_str).collect();
        names.sort();                                // seznam obstoječih imen, po abecedi
        let msg = format!("atlas '{key}' has no region '{region}' (it has: {})", names.join(", "));
        return Err(DataError::new(&region_data.loc, msg));   // javi pri vrstici region:
    }
    Ok(())
}
```

#### `fn png_size(path) -> Result<(u32, u32), String>`

```rust
fn png_size(path: &Path) -> Result<(u32, u32), String> {
    let bytes = std::fs::read(path).map_err(|_| format!("image not found: {}", path.display()))?;
    if bytes.len() < 24 || bytes[..8] != PNG_SIGNATURE {   // vsak PNG se začne z istimi 8 bajti
        return Err(format!("not a PNG file: {}", path.display()));
    }
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);   // bajti 16–19
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);  // bajti 20–23
    Ok((width, height))
}
```
- Za 8-bajtnim podpisom je prvi blok PNG datoteke (IHDR), ki na bajtih 16–24
  hrani širino in višino kot dve 4-bajtni števili, zapisani od najpomembnejšega
  bajta naprej (`be` = big-endian).

### 3.2 `engine/src/graphics/sprite.rs`

Štiri nova polja v `Sprite`:

| Polje | Privzeto | Pomen |
|---|---|---|
| `atlas: Option<String>` | `None` | v katerem atlasu je slika |
| `region: Option<String>` | `None` | ime slike v atlasu |
| `flip_x: bool` | `false` | riši zrcaljeno levo-desno |
| `offset: Vec2` | `[0, 0]` | zamik risanja glede na entiteto (trkalnik se ne premakne) |

- `Sprite` ni več `Copy`, ker `String` ne more biti kopiran bit za bitom (samo
  `clone`).
- `RenderPlugin::build` zdaj tudi `init_resource::<Atlases>()` in
  `init_resource::<Hud>()`, da vira vedno obstajata.

### 3.3 `engine/src/graphics/hud.rs`

```rust
#[derive(Resource, Debug, Default, Clone)]
pub struct Hud {
    pub lines: Vec<String>,     // vrstice besedila; platforma jih izpiše zgoraj levo
}
```
Engine ne ve, kaj je na zaslonu (točke, življenja …). Igra zapiše besedilo,
platforma ga nariše. Tako platforma ostane neodvisna od igre.

### 3.4 `engine/src/scene/level.rs`

#### `check_all` (spremenjena)

```rust
let atlases = assets.keys("atlases");            // NOVO: vse datoteke v atlases/
...
for key in &atlases {
    errors.extend(atlas(world, key).err());      // NOVO: prevedi vsak atlas, zberi napake
}
for key in &prefabs {
    match prefab(world, key) {
        Ok(compiled) => {
            if let Some((_, sprite)) = compiled.components.get("Sprite") {
                errors.extend(check_sprite(world, sprite).err());   // NOVO: preveri sliko prefaba
            }
        }
        Err(e) => errors.push(e),                // prefab sam ima napako
    }
}
...
(atlases.len() + prefabs.len() + levels.len() + has_input as usize, errors)   // atlasi štejejo med preverjene
```
- `compiled.components` vsebuje podatke, že **združene** z očetom (`extends`),
  zato se preveri tudi podedovani `atlas`.
- `errors.extend(x.err())` doda napako, če je, sicer nič.

#### `level` (spremenjena)

```rust
if let Some(overrides) = &components {           // vnos stopnje spreminja komponente
    build_overrides(world, &compiled, overrides)?;
    for (k, v) in overrides.map("components")? { // za vsako spremenjeno komponento
        if k.name == "Sprite" {                  // samo Sprite ima sliko
            let merged = merged_over(&compiled.components, k, v);   // sprememba prek prefabovega Sprite
            check_sprite(world, &merged)?;       // preveri rezultat
        }
    }
}
```
- Brez združevanja bi `{Sprite: {region: red_run_0}}` izgubil prefabov `atlas`.
- Združevanje obdrži vrstice: napaka v stopnji kaže na stopnjo, podedovana
  vrednost na prefab.

### 3.5 `engine/src/scene/prefab.rs`

Samo `fn merged_over` je zdaj `pub(crate)` (viden v celem engine crate-u), da ga
lahko kliče `level.rs`. Funkcija se ni spremenila: vzame prefabove podatke
komponente in čez njih položi spremembo, polje za poljem.

### 3.6 `engine/src/assets/reload.rs`

```rust
let old_atlases = std::mem::take(&mut world.resource_mut::<Atlases>().compiled);
    // vzemi stare atlase ven (vir ostane prazen), da check_all spodaj vse prevede na novo
...
} else {                                          // nove datoteke imajo napako
    ...
    world.resource_mut::<Atlases>().compiled = old_atlases;   // vrni stare, igra teče naprej
}
```
Popolnoma enako, kot je bilo že narejeno za `Prefabs`.

### 3.7 `engine/src/input/actions.rs`

```rust
impl InputBindings {
    pub fn just_pressed(&self, raw: &RawInput, action: &str) -> bool {
        self.actions.get(action)                           // tipke te akcije iz input.yaml (če obstaja)
            .is_some_and(|keys| keys.iter().any(|k| raw.just_pressed(k)))  // je bila katera pritisnjena ta okvir?
    }
}
```
- **Zakaj ne `ActionState`:** `ActionState.just_pressed` izprazni prvi tik, ki
  se izvede. Med pavzo pa tikov ni, zato ga ni mogoče uporabiti za tipko, ki
  mora delovati vsak okvir.
- Za igranje se še vedno uporabljajo `ActionState` in dogodki `Input.<akcija>`.

---

## 4. Platforma (`platform/src/lib.rs`)

### `run` (spremenjena vrstica)

```rust
app.add_systems(phase::Render, (draw_sprites, draw_hitboxes, draw_hud).chain());
```
`chain()` pomeni: točno v tem vrstnem redu. Najprej slike, čez njih hitboxi, na
vrhu besedilo.

### `draw_sprites` (spremenjena)

```rust
fn draw_sprites(
    time: Res<Time>,
    atlases: Res<Atlases>,                               // NOVO: prevedeni atlasi
    mut textures: Local<HashMap<PathBuf, Texture2D>>,    // NOVO: naložene slike (na GPU)
    sprites: Query<(&GlobalTransform, &PrevGlobal, &Sprite)>,
) {
    if atlases.is_changed() {         // vroče nalaganje je atlase prevedlo na novo …
        textures.clear();             // … zato tudi slike naloži znova
    }
    clear_background(...);
    let center = ...;                 // izhodišče sveta je sredina okna
    let alpha = ...;                  // med prejšnjim in zdajšnjim tikom (gladko gibanje)
    ...
    for (global, prev, sprite) in list {
        let t = prev.0.unwrap_or(*global).lerp(global, alpha);   // položaj med tikoma
        let mirror = if sprite.flip_x { -1.0 } else { 1.0 };     // zrcaljena slika zrcali tudi zamik
        let offset = vec2(sprite.offset.x * mirror, sprite.offset.y) * t.scale;  // zamik × velikost
        let p = t.pos + Vec2::from_angle(t.rot).rotate(offset) + center;
            // zamik se obrne z entiteto; p = središče risanja na zaslonu
        if let Some((texture, region)) = picture(sprite, &atlases, &mut textures) {
            let size = sprite.size * t.scale;
            draw_picture(&texture, region, p, size, t.rot, sprite.flip_x);   // nariši sliko …
            continue;                 // … in preskoči risanje lika
        }
        ...                           // sicer kot prej: krog ali pravokotnik
    }
}
```
- `Local<...>` je pomnilnik, ki pripada samo temu sistemu in živi, dokler živi
  igra.
- `is_changed()` je `true`, ko je kdo vir spremenil prek `resource_mut` (to
  naredi `reload.rs`).

### `picture`

```rust
fn picture(sprite, atlases, textures) -> Option<(Texture2D, Region)> {
    let atlas = atlases.compiled.get(sprite.atlas.as_deref()?)?;  // atlas po imenu; ni atlasa -> None (riši lik)
    let region = *atlas.regions.get(sprite.region.as_deref()?)?;  // del po imenu (kopija)
    let path = atlas.path.as_ref()?;                              // pot do slike
    if !textures.contains_key(path) {                             // prvič potrebujemo to sliko
        let bytes = std::fs::read(path).ok()?;                    // preberi datoteko
        let texture = Texture2D::from_file_with_format(&bytes, None);  // dekodiraj PNG, naloži na GPU
        texture.set_filter(FilterMode::Nearest);                  // pikslasta grafika ostane ostra
        textures.insert(path.clone(), texture);                   // shrani za naslednjič
    }
    Some((textures[path].clone(), region))   // clone kopira samo kazalec, ne slike
}
```
- `?` za `Option` pomeni: če je `None`, vrni `None`. Vsaka manjkajoča stvar
  pomeni "riši kot lik".

### `draw_picture`

```rust
fn draw_picture(texture, region, center, size, rot, flip_x) {
    let corner = center - size / 2.0;   // Macroquad hoče zgornji levi kot, mi imamo središče
    let Region { x, y, w, h } = region;
    let params = DrawTextureParams {
        source: Some(Rect::new(x as f32, y as f32, w as f32, h as f32)),  // kateri del atlasa
        dest_size: Some(size),          // kako velik na zaslonu
        rotation: rot,                  // pivot je None: vrti se okoli središča
        flip_x,                         // zrcaljenje
        ..Default::default()            // ostalo privzeto
    };
    draw_texture_ex(texture, corner.x, corner.y, WHITE, params);   // WHITE = brez obarvanja
}
```
- Barva bi se pomnožila s sliko. Privzeta barva `Sprite` je rdeča, zato se za
  slike uporabi bela.

### `draw_hud`

```rust
fn draw_hud(hud: Res<Hud>) {
    for (i, line) in hud.lines.iter().enumerate() {          // i = zaporedna številka vrstice
        draw_text(line, 12.0, 28.0 + 24.0 * i as f32, 28.0, WHITE);
            // x = 12; y je spodnji rob črk, zato prva vrstica na 28, ne 0;
            // vsaka naslednja 24 nižje; velikost pisave 28
    }
}
```

### `toggle_debug`

```rust
fn toggle_debug(raw: Res<RawInput>, bindings: Res<InputBindings>, mut debug: ResMut<DebugDraw>) {
    if bindings.just_pressed(&raw, "toggle_hitboxes") {   // tipka iz input.yaml (0)
        debug.hitboxes = !debug.hitboxes;                 // vklopi / izklopi
    }
}
```
- Tipka `0` se v Macroquadu imenuje `key0`, ne `0`.

---

## 5. Igra (`game/src/lib.rs`)

### 5.1 `GamePlugin::build`, kjer se vse poveže

```rust
app.register_component::<Player>("Player");   // vsaka komponenta, ki jo YAML lahko imenuje …
app.register_component::<Runner>("Runner");   // … mora biti registrirana z imenom
app.register_component::<Facing>("Facing");
app.register_component::<Circle>("Circle");
app.register_component::<Hand>("Hand");
app.register_component::<Weapon>("Weapon");
app.register_component::<Enemy>("Enemy");
app.register_component::<Health>("Health");
app.world.init_resource::<Score>();            // točke, začnejo pri 0
app.add_systems(phase::Startup, start_room);   // enkrat ob zagonu
app.add_systems(phase::Update, show_score);    // vsak okvir
app.add_systems(
    phase::Decide,                             // vsak tik, preden se kaj premakne
    (
        drag,
        player_fast_fall.after(player_intent), // po tem, ko engine prebere tipke
        move_runner.after(player_fast_fall),   // po tem, ko vemo za hiter padec
        turn_to_intent.after(player_intent),   // po tem, ko je Intent zapisan
        face_sprite.after(turn_to_intent),     // obrni sliko, ko vemo smer
        hold_weapon.after(turn_to_intent),     // postavi orožje, ko vemo smer
    ),
);
let mut bus = app.world.resource_mut::<EventBus>();
bus.observe("DataReloaded", restart_room);     // vroče nalaganje -> soba znova
bus.observe("Input.jump", buffer_jump);        // skok
bus.observe("Hit", weapon_hits);               // trk -> škoda
bus.observe("Input.attack", start_attack);     // levi klik -> sunek
bus.observe("Killed", count_kill);             // uboj -> točka
```
- **Sistem** se kliče sam, vsak tik ali okvir, in dobi poizvedbe (`Query`) in
  vire (`Res`).
- **Odziv na dogodek** (`observe`) se kliče, ko nekdo sproži dogodek s tem
  imenom, in dobi celoten `World` ter dogodek.

### 5.2 Oznaki `Player`, `Enemy`

```rust
#[derive(Component, Debug, Clone, Default, Deserialize)]
pub struct Player;      // brez polj: pove samo, KAJ entiteta je
pub struct Enemy;
```
V YAML: `Player: {}`. Kaj entiteta **dela**, določajo druge komponente.

### 5.3 `Runner`: tek in skok

```rust
pub struct Runner {
    pub run_speed: f32,      // največja hitrost teka
    pub ground_accel: f32,   // pospešek na tleh
    pub air_accel: f32,      // pospešek v zraku
    pub jump_speed: f32,     // hitrost navzgor ob skoku
    pub jump_buffer: f32,    // koliko sekund pred pristankom skok še velja
    pub fast_fall: f32,      // dodatna sila navzdol pri hitrem padcu
    #[serde(skip)] pub jump_left: f32,      // STANJE: koliko časa še čaka skok
    #[serde(skip)] pub fast_falling: bool,  // STANJE: ali naj ta tik pada hitreje
}
```
- `#[serde(skip)]` pomeni, da polja ni v YAML. To je stanje, ne nastavitev.
- `jump_left` in `fast_falling` sta **zahtevi od zunaj**: za igralca ju nastavijo
  tipke, za sovražnika ju bo nastavil AI. `move_runner` ju samo bere.

### 5.4 `Facing`: smer pogleda

```rust
#[serde(default, deny_unknown_fields)]
pub struct Facing {
    pub dir: f32,     // < 0 levo; 0 (privzeto) in več desno
}
```
`Facing: {}` gleda desno, `Facing: {dir: -1}` levo.

### 5.5 `buffer_jump` (odziv na `Input.jump`)

```rust
fn buffer_jump(world: &mut World, ev: &mut GameEvent) {
    if let Some(mut runner) = ev.target.and_then(|e| world.get_mut::<Runner>(e)) {
        // ev.target = entiteta, na kateri je dogodek (igralec); vzemi njen Runner
        runner.jump_left = runner.jump_buffer;   // zahtevaj skok, ki velja jump_buffer sekund
    }
}
```

### 5.6 `player_fast_fall` (sistem)

```rust
fn player_fast_fall(actions: Res<ActionState>, mut runners: Query<&mut Runner, With<PlayerControlled>>) {
    for mut runner in &mut runners {                       // samo entitete, ki jih vodijo tipke
        runner.fast_falling = actions.is_down("fast_fall"); // ali je S / dol pritisnjen
    }
}
```
To je edino mesto, kjer tipkovnica vpliva na `Runner`.

### 5.7 `move_runner` (sistem)

```rust
let dt = time.dt as f32;                          // dolžina tika v sekundah
for (mut runner, intent, mut vel, grounded) in &mut runners {
    let accel = if grounded.on_ground { runner.ground_accel } else { runner.air_accel };
    vel.v.x = move_towards(vel.v.x, intent.dir.x * runner.run_speed, accel * dt);
        // hitrost x se približa želeni (smer × največja hitrost), največ za accel·dt na tik

    if runner.jump_left > 0.0 && grounded.on_ground {   // skok čaka in stojimo na tleh
        vel.v.y = -runner.jump_speed;                    // navzgor (y kaže dol, zato minus)
        runner.jump_left = 0.0;                          // skok porabljen
    } else {
        runner.jump_left = (runner.jump_left - dt).max(0.0);   // čakanje se izteka
    }

    if !grounded.on_ground && runner.fast_falling {
        vel.v.y += runner.fast_fall * dt;                // v zraku in hiter padec: dodatno navzdol
    }
}
```

### 5.8 `turn_to_intent` (sistem)

```rust
for (intent, mut facing) in &mut lookers {
    if intent.dir.x != 0.0 {                      // samo, če lik hoče levo ali desno
        facing.dir = intent.dir.x.signum();       // -1 ali 1; brez vnosa ostane prejšnja smer
    }
}
```

### 5.9 `face_sprite` (sistem)

```rust
for (facing, mut sprite) in &mut q {
    sprite.flip_x = facing.dir < 0.0;             // gleda levo -> zrcaljena slika
}
```

### 5.10 `Hand`: roka nosilca

```rust
pub struct Hand {
    pub pos: Vec2,     // kje je roka glede na središče lika (ko gleda desno)
    pub angle: f32,    // kot v stopinjah; 0 = desno, negativno = navzgor
}
```
Roka je del **lika**, ne orožja: je odvisna od slike lika in se bo pri animaciji
spreminjala po okvirjih. Zato lahko katero koli orožje pade v katero koli roko.

### 5.11 `Weapon` in pomožne funkcije

```rust
pub struct Weapon {
    #[serde(default)] pub center: Vec2,            // sredina orožja, merjeno od roke
    #[serde(default = "one")] pub damage: f32,     // škoda (privzeto 1)
    #[serde(default)] pub reach: f32,              // kako daleč sune (privzeto 0 = ne sune)
    #[serde(default = "quarter")] pub thrust_time: f32,  // trajanje sunka (privzeto 0,25 s)
    #[serde(skip)] pub thrust_left: f32,           // STANJE: koliko sunka je še ostalo
}

fn one() -> f32 { 1.0 }         // serde za privzeto vrednost enega polja potrebuje funkcijo
fn quarter() -> f32 { 0.25 }
```

```rust
fn thrust_out(weapon: &Weapon) -> f32 {
    if weapon.thrust_left <= 0.0 || weapon.thrust_time <= 0.0 {
        return 0.0;                                     // ni sunka (in brez deljenja z 0)
    }
    let done = 1.0 - weapon.thrust_left / weapon.thrust_time;   // 0 na začetku, 1 na koncu
    (done * std::f32::consts::PI).sin()                 // sin od 0 do π: 0 → 1 → 0, gladko ven in nazaj
}
```

### 5.12 `start_attack` (odziv na `Input.attack`)

```rust
fn start_attack(world: &mut World, ev: &mut GameEvent) {
    let Some(holder) = ev.target else { return };                 // kdo je kliknil (igralec)
    let Some(children) = world.get::<Children>(holder) else { return };  // njegovi otroci
    let children: Vec<Entity> = children.iter().collect();        // kopija seznama, da je world spet prost
    for child in children {
        if let Some(mut weapon) = world.get_mut::<Weapon>(child) {  // samo otroci z Weapon
            if weapon.thrust_left == 0.0 {                        // ni že sredi sunka
                weapon.thrust_left = weapon.thrust_time;          // začni sunek
            }
        }
    }
}
```
- Kopija seznama je potrebna, ker Rust ne pusti hkrati brati `Children` in
  spreminjati `Weapon` v istem `World`.

### 5.13 `hold_weapon` (sistem)

```rust
fn hold_weapon(
    time: Res<Time>,
    holders: Query<(&Hand, &Facing)>,                         // nosilci: imajo roko in smer
    mut weapons: Query<(&mut Weapon, &ChildOf, &mut Transform, &mut Sprite)>,  // orožja in njihov oče
) {
    let dt = time.dt as f32;
    for (mut weapon, child_of, mut t, mut sprite) in &mut weapons {
        let Ok((hand, facing)) = holders.get(child_of.parent()) else { continue };
            // oče orožja; če nima Hand in Facing, orožja ne premikamo
        weapon.thrust_left = (weapon.thrust_left - dt).max(0.0);   // sunek teče
        let out = weapon.reach * thrust_out(&weapon);             // trenutni podaljšek (0..reach)
        let side = if facing.dir < 0.0 { -1.0 } else { 1.0 };     // -1 = levo
        let angle = hand.angle.to_radians();                      // stopinje -> radiani
        let held = hand.pos + Vec2::from_angle(angle).rotate(weapon.center + Vec2::new(out, 0.0));
            // center (+ sunek vzdolž orožja) zavrti za kot roke in prištej roko:
            // sredina orožja, ko lik gleda desno
        t.pos = Vec2::new(held.x * side, held.y);                 // gleda levo: zrcali x
        t.rot = angle * side;                                     // in obrni kot v drugo smer
        sprite.flip_x = side < 0.0;                               // in zrcali sliko
    }
}
```
- **Zakaj je entiteta na sredini orožja, ne v roki:** trkalnik je vedno
  centriran na entiteto. Če je entiteta na sredini sulice, trkalnik pokrije
  sulico. `Sprite.offset` samo še premakne sliko okoli te sredine.
- **Velikost lika:** `Transform` orožja je relativen na očeta, zato `scale: 2`
  lika podvoji tudi orožje, njegov položaj in trkalnik.

### 5.14 `Health` in `weapon_hits` (odziv na `Hit`)

```rust
pub struct Health {
    pub hp: f32,    // koliko je ostalo; pri 0 entiteta izgine
    pub max: f32,   // največ (za zdravljenje in vrstice življenj kasneje)
}
```

```rust
fn weapon_hits(world: &mut World, ev: &mut GameEvent) {
    let Some(weapon) = ev.target else { return };       // Hit se sproži na OBEH entitetah trka
    let thrusting = world.get::<Weapon>(weapon).filter(|w| w.thrust_left > 0.0);
    let Some(damage) = thrusting.map(|w| w.damage) else { return };
        // nadaljuj le, če je cilj dogodka orožje IN je sredi sunka
    let Some(other) = ev.get("other").as_entity() else { return };   // česa se je dotaknilo
    let Some(mut health) = world.get_mut::<Health>(other) else { return };  // brez Health (zid): nič
    health.hp -= damage;                                 // vzemi življenja
    let (hp, dead) = (health.hp, health.hp <= 0.0);      // zapomni si, preden health spustimo
    let text = format!("{} hits {}: {hp} hp left", label(world, weapon), label(world, other));
    world.resource_mut::<Log>().info(text);              // v dnevnik: "spear#12 hits red#9: 2 hp left"
    if dead {
        fire(world, GameEvent::new("Killed").on(other).with("by", weapon));
            // PREJ sproži "Killed", da odzivi še vidijo ubitega
        world.despawn(other);                            // odstrani ga; njegovi otroci (sulica) gredo z njim
    }
}
```
- **Kdo lahko koga zadane**, določata `layer` in `mask` trkalnikov.
  Igralčeva sulica ima `PlayerWeapon` z masko `[Enemy]`, sovražnikova
  `EnemyWeapon` z masko `[Player]`. Lastnega nosilca orožje nikoli ne zadane
  (fizika prezre pare z istim korenom).
- **Pozor:** `Hit` se sproži le, ko se dotik **začne**. Če se sulica dotika
  sovražnika že pred klikom, sunek ne šteje.

### 5.15 `Score`, `count_kill`, `show_score`: točke

```rust
#[derive(Resource, Debug, Default)]
pub struct Score { pub points: u32 }       // vir: ena vrednost za celo igro

fn count_kill(world: &mut World, ev: &mut GameEvent) {
    let Some(killed) = ev.target else { return };       // kdo je bil ubit
    if world.get::<Enemy>(killed).is_none() {
        return;                                          // samo sovražniki dajo točke
    }
    let mut score = world.resource_mut::<Score>();
    score.points += 1;                                   // +1
    let text = format!("+1 point ({})", score.points);
    world.resource_mut::<Log>().info(text);              // v dnevnik
}

fn show_score(score: Res<Score>, mut hud: ResMut<Hud>) {
    hud.lines = vec![format!("Points: {}", score.points)];   // vsak okvir na novo; platforma izpiše
}
```
`restart_room` (vroče nalaganje) postavi `Score.points` na 0.

### 5.16 Kar je odstranjeno

- Stari `Player` z vsemi nastavitvami teka je razdeljen na `Runner`, `Facing` in
  oznako `Player`. `move_player` je zdaj `move_runner`.
- `Enemy` je bil kopija `Player` z `hp`. Zdaj je oznaka; `hp` je v `Health`.
- Prazna funkcija `attack` je nadomeščena s `start_attack`.

---

## 6. Podatki

Podrobno o vsakem polju piše `game/data/README.md`. Tukaj je le, kaj je v
datotekah in zakaj.

### `atlases/chars.yaml` + `atlas.png`

- Slika je 192 × 320 pikslov, vsak lik je 32 × 32.
- Vrstice si sledijo od zgoraj navzdol: `red_idle`, `red_run`, `red_jump`,
  `red_attack`, `blue_idle`, `blue_run`, `blue_jump`, `blue_stab`, `blue_throw`.
- Zadnja vrstica vsebuje orožja: `spear`, `slash`, `spear_thrown`.

### `prefabs/characters/base.yaml`

Kar ima vsak lik: `Transform` s `scale: 2` (32-pikselna grafika na zaslonu
64 velika), `Velocity`, `Intent`, `Facing`, `Grounded`, `Body`, `Collider`
32 × 64 brez sloja, `Runner` z vsemi števili in `Health: {hp: 3, max: 3}`.

### `prefabs/player.yaml`

```yaml
extends: characters/base               # vse iz base
components:
  Player: {}                           # oznaka
  PlayerControlled: {}                 # tipke polnijo njegov Intent
  Collider: {layer: Player}            # združi se z base: oblika in velikost ostaneta
  Hand: {pos: [10, -1], angle: -10}    # roka v sliki blue_idle_0
  Sprite: {atlas: chars, region: blue_idle_0, size: [64, 64], layer: 1}
children:
  - prefab: items/spear                # sulica je otrok
```
Hand `[10, -1]` je `hand_front` (21, 15,5) iz `animations/atlas.yaml`, minus
središče ploščice (16, 16), krat 2.

### `prefabs/enemies/red.yaml`

Enako kot igralec, a z oznako `Enemy`, `Facing: {dir: -1}` (gleda levo),
slojem `Enemy`, rdečo sliko in svojo roko. Njegova sulica ima v vnosu
`children:` spremenjen trkalnik: `{layer: EnemyWeapon, mask: [Player]}`.
Brez AI stoji pri miru.

### `prefabs/items/spear.yaml`

```yaml
Sprite: {atlas: chars, region: spear, size: [64, 64], layer: 2, offset: [1, -2]}
Weapon: {center: [7, 0], damage: 1, reach: 20, thrust_time: 0.25}
Collider: {shape: rect, size: [60, 6], layer: PlayerWeapon, mask: [Enemy], sensor: true}
```

Števila izhajajo iz ploščice sulice (32 × 32, merjeno v pikslih):
- Ročaj je pri (12, 17), sredina droga pri (15,5, 17), drog meri 30 × 3.
- `center: [7, 0]` = (sredina − ročaj) × 2: od roke do sredine.
- `offset: [1, -2]` = (središče ploščice (16, 16) − sredina droga) × 2.
- `size: [60, 6]` = drog × 2.
- `sensor: true` pomeni, da sulica javi trk, a nikogar ne odrine.

### `levels/room.yaml`

Dodan je `- {prefab: enemies/red, at: [50, 100]}`.

### `input.yaml`

```yaml
attack:     [mouse_left]                # sunek
toggle_hitboxes: [key0]                 # hitboxi (deluje tudi med pavzo)
```
Akcije `drag` ni več. Krogle zato ni mogoče vleči, čeprav je sistem `drag`
še v kodi.

---

## 7. Znane težave (za naslednjič)

| Težava | Vzrok | Rešitev |
|---|---|---|
| `cargo test` obvisi | `the_player_can_jump_onto_the_box` teče desno `while x < 40`. Sovražnik pri x = 50 mu zapre pot, zanka pa nima omejitve. | Sovražnika premakni za škatlo (npr. `at: [260, 100]`) ali zanki v `game/tests/demo.rs` dodaj omejitev. |
| 2 testa položaja igralca padeta | Igralec ima `scale: 2`, `PLAYER_SIZE` pa je še 32 × 64. | `PLAYER_SIZE = Vec2::new(64.0, 128.0)` v `game/tests/demo.rs`. |
| 2 testa vlečenja krogle padeta | Krogla ima gravitacijo, akcija `drag` pa nima več tipke. | Dodaj tipko za `drag` ali odstrani krogo in teste. |
| Sunek ne šteje, če se sulica že dotika | `Hit` se sproži le ob začetku dotika. | Med sunkom brati `Contacts.touching`. |
| Ko igralec umre, se nič ne zgodi | Ni pravila za poraz. | Stanje `GameOver` (engine ga že ima, `AppState`). |
| Sovražnik stoji | Ni AI. | Sistem, ki piše sovražnikov `Intent` in `thrust_left`. |
| `animations/atlas.yaml` se ne bere | Animacij še ni. | Sistem animacij, ki menja `Sprite.region` in `Hand` po okvirjih. |
