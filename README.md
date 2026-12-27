# continuously-camera-recorder

iPhone kamerasını (DroidCam ile) veya bilgisayara bağlı bir kamerayı sürekli kaydeder.
Sadece son dakikaları tutar, eskisini siler. "Kaydı Kalıcı Yap" o dakikaları tek bir video dosyası yapar.

## Kullanım

1. `cargo run --release`
2. "Kamera konfigürasyonu ekle": kameraya ad ver, listeden seç, ayarlarını yap. Seçtiğin kameranın
   görüntüsü formun sağında küçük olarak görünür.
3. Birden çok kamera eklediysen üstteki listeden hangisinin kaydedileceğini seç.

Kamera eklenmeden kayıt yapılmaz. Bağlantı koparsa 2 saniyede bir yeniden denenir.

iPhone için DroidCam'i aç ve ekranda açık bırak. USB'de telefon sorarsa "Güven"e bas.

Pencereyi kapatınca kayıt durmaz, uygulama sistem tepsisinde (tray) çalışır. Oradan "Aç" ile geri
gelir, "Çıkış" ile kapanır.

## Menü ve kısayollar

Üstte Dosya, Düzen, Görünüm ve Yardım menüleri var. Kısayolların listesi: Yardım > Kısayollar.
`Ctrl+Q` uygulamayı tamamen kapatır ve kaydı durdurur, `Ctrl+W` sadece pencereyi kapatır.

## Dil

Türkçe ve İngilizce var: Görünüm > Dil. İlk açılışta sistemin dili kullanılır.
Metinler `src/language/tr.toml` ve `src/language/en.toml` dosyalarında, derlerken programın içine girer.

## Kurulum

`./install/install.sh` uygulamayı derler, uygulama menüsüne ekler ve oturum açılınca başlatır.
Açılışta pencere gelmez, uygulama tray'de kayda başlar. Kodu değiştirince aynı komutu yeniden çalıştır.

- Durum: `systemctl --user status continuously-camera-recorder`
- Açılışta başlamasın: `systemctl --user disable continuously-camera-recorder`

## Loglar

Varsayılan seviye `warn`. `RUST_LOG` ayarlıysa o kullanılır: `RUST_LOG=info cargo run --release`

Kurulu uygulamanın logları: `journalctl --user -u continuously-camera-recorder -f`

Kurulu uygulamada seviyeyi değiştirmek için `~/.config/environment.d/rust-log.conf` dosyasına
`RUST_LOG=info` yaz, sonra oturumu kapatıp aç.

## Ayarlar

- Kamera ayarları: DroidCam IP ve port, çözünürlük, FPS, ne kadarının saklanacağı (5 dakika - 24 saat).
- Genel ayarlar: dosya formatı (mp4, mkv, mov), kayıt klasörü ve videonun sağ altında tarih-saat.

Dosyası: `~/.config/continuously-camera-recorder/settings.toml`

Kayıt klasöründe:

- `Mutfak_....mp4`: kalıcı yaptığın videolar
- `parts/`: sürekli kaydın 10 saniyelik parçaları, her kamera için ayrı klasörde. Süresi geçenler
  kendiliğinden silinir.

Son dakikalarda çözünürlük veya FPS değiştiyse yine tek video çıkar: hepsi en yüksek çözünürlüğe çevrilir.

Kayıt klasörü silinirse yeniden oluşturulur ve kayıt sıfırdan devam eder. Klasör değişirse yeni
klasörde sıfırdan başlar, eski klasördeki dosyalar olduğu gibi kalır.

Gerekenler: `ffmpeg`, USB için `usbmuxd`.

## iPhone olmadan deneme

`cargo run --example fake_phone` sahte bir telefon açar. Kamera eklerken "iPhone (DroidCam, Wi-Fi)"
ve `127.0.0.1` seç.
