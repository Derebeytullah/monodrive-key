# monodrive key

[English](README.md)

Kısayolla ekranın sağ alt köşesinde açılan, PIN korumalı, hafif bir şifre yöneticisi.
Rust + eframe (glow) + SQLite. Linux ve Windows'ta çalışır.

## Özellikler

- PIN ile kilit açma (ilk açılışta PIN oluşturulur, yanlış denemelerde artan bekleme)
- İsimlendirilmiş kayıtlar: ad, kullanıcı adı, şifre, notlar
- Arama, ekleme, düzenleme, silme
- Şifre üretici (uzunluk, A-Z / a-z / 0-9 / sembol)
- Panoya kopyalama: 30 sn sonra pano otomatik temizlenir
- Göster: şifre 10 sn görünür, sonra bellekten silinir

## İndirme

Her sürümün hazır derlenmiş dosyaları [Releases](../../releases) sayfasında:

| Platform | Dosya |
|---|---|
| Linux x86_64 | `monodrive-key-<sürüm>-linux-x86_64.tar.gz` |
| Windows x86_64 | `monodrive-key-<sürüm>-windows-x86_64.zip` |

İndirmeyi doğrulamak için her sürümde bir `SHA256SUMS.txt` dosyası bulunur:

```sh
sha256sum -c SHA256SUMS.txt --ignore-missing
```

## Güvenlik

- Anahtar PIN'den **Argon2id** (64 MiB, 3 tur) ile türetilir; PIN hiçbir yerde saklanmaz.
- Şifreler ve notlar **XChaCha20-Poly1305** ile kayıt başına rastgele nonce kullanılarak şifrelenir.
  Veritabanında düz metin olarak yalnızca ad ve kullanıcı adı (arama için) bulunur.
- Şifreler sadece kopyalama/gösterme anında çözülür; anahtar ve çözülmüş değerler `zeroize` ile
  bellekten silinir. Pencere kapanınca veya kilitlenince anahtar düşürülür.

Veritabanı konumu:

| Platform | Yol |
|---|---|
| Linux | `~/.local/share/monodrive-key/vault.db` |
| Windows | `%APPDATA%\monodrive-key\data\vault.db` |

> PIN'i unutursan veriler kurtarılamaz. Yedek için `vault.db` dosyasını kopyalaman yeterli.

Bir güvenlik açığı bulduysan herkese açık issue açmadan önce [SECURITY.md](SECURITY.md) dosyasını oku.

## Derleme

```sh
cargo build --release
```

Çıktı: `target/release/monodrive-key` (Windows'ta `monodrive-key.exe`). SQLite binary'nin içine
gömülüdür, ek DLL gerekmez.

Linux'ta derleme için Wayland ve xkbcommon başlık dosyaları gerekir, örn. Debian/Ubuntu'da:

```sh
sudo apt install pkg-config libwayland-dev libxkbcommon-dev
```

## Kurulum ve kısayol

Uygulama arka planda çalışmaz; kısayola her bastığında açılır. Açıkken tekrar basarsan kapanır.
Pencere dışına tıklamak veya `Esc` da kapatır.

### Linux (GNOME)

```sh
install -Dm755 target/release/monodrive-key ~/.local/bin/monodrive-key
```

Ayarlar → Klavye → Klavye Kısayolları → Özel Kısayollar → **+**
- Ad: `monodrive key`
- Komut: `/home/<kullanıcı>/.local/bin/monodrive-key`
- Kısayol: örn. `Super+K`

Wayland oturumunda pencere sağ alt köşeye konumlanabilsin diye uygulama XWayland üzerinden açılır.

### Windows

1. `monodrive-key.exe`'yi kalıcı bir klasöre koy (örn. `C:\Tools\monodrive-key\`).
2. Exe'ye sağ tıkla → **Kısayol oluştur** ve kısayolu
   `%APPDATA%\Microsoft\Windows\Start Menu\Programs` klasörüne taşı.
3. Kısayola sağ tıkla → **Özellikler** → **Kısayol tuşu** alanına tıklayıp örn. `Ctrl+Alt+K` bas.

## Klavye

| Tuş | İşlev |
|---|---|
| `Enter` (aramada) | İlk sonucun şifresini kopyala |
| `Ctrl+N` | Yeni kayıt |
| `Ctrl+S` | Kaydet (formda) |
| `Ctrl+L` | Kilitle |
| `Esc` | Formdan geri dön / pencereyi kapat |

## Logo

`assets/logo.png` (arayüz ve pencere ikonu) ve `assets/logo.ico` (Windows exe ikonu) dosyalarını
kendi logonla değiştirip yeniden derle. PNG için 256×256 yeterli.

## Katkı

[CONTRIBUTING.md](CONTRIBUTING.md) dosyasına bak. Sürüm çıkarma adımları [RELEASING.md](RELEASING.md) içinde.

## Lisans

[MIT](LICENSE)
