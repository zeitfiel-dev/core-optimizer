# Core Optimizer — Güvenlik, Şeffaflık & Geri Alınabilirlik Politikası

Core Optimizer, klasik reklamlı / kara kutu "PC Optimizer" araçlarına karşı **%100 şeffaf, sıfır telemetri ve her adımı geri alınabilir** olacak şekilde saf Rust ile geliştirilmiştir.

## 1. Ne Yapmaz? (Kesin Kırmızı Çizgiler)
- **Sıfır telemetri ve sıfır reklam:** Arka planda hiçbir sunucuya kullanım verisi, donanım kimliği veya dosya listesi göndermez. Yalnızca siz açıkça "Güncellemeleri Denetle" butonuna bastığınızda GitHub Releases adresini veya "DNS Hızını Ölç" dediğinizde bilinen genel DNS sunucularını sorgular.
- **Kişisel dosyalarınıza dokunmaz:** `Belgelerim (Documents)`, `Masaüstü`, `Resimler`, şifreler ve tarayıcı oturum dosyaları hiçbir temizlik kuralına dahil edilmez.
- **Depolama temizliği geri alınabilirdir:** Önbellek, geçici dosya ve Eski İndirilenler temizliği dosyaları kalıcı olarak silmek yerine **Windows Geri Dönüşüm Kutusu'na (`SHFileOperationW` + `FOF_ALLOWUNDO`)** taşır (çıkışta isteğe bağlı inceleme/boşaltma ekranı ile). *(Yalnızca **Uygulama Kaldırıcı** modülü, açık kullanıcı onayı sonrası seçilen uygulama kalıntılarını ve kayıt defteri anahtarlarını kalıcı olarak siler.)*
- **Çekirdek sürücüsü (kernel driver) kurmaz:** Güvenlik riski oluşturan imzasız çekirdek sürücüleri yüklemez; yalnızca standart belgelenmiş Windows API'lerini kullanır.
- **Fan hızlarınızı kapsül geçişlerinde bozmaz:** Anakart/BIOS PWM fan eğrilerine müdahale etmez.

## 2. Kullandığı Standart Windows Mekanizmaları
| Özellik | Kullanılan Standart Mekanizma | Geri Alma Yöntemi |
| :--- | :--- | :--- |
| Performans Modları | `HKCU` GameMode/GameDVR/Görsel ayarlar (Güç Planı/voltaj/fan değiştirilmez) | Otomatik `BackupSnapshot` (1 tıkla geri al) |
| EcoQoS Arka Plan Freni | `SetProcessInformation(ProcessPowerThrottling)` | Kapsül kapanınca / tek tıkla eski önceliğe dönüş |
| Akıllı DNS & TCP/IP | `netsh`, `IcmpSendEcho`, kayıt defteri | Otomatik `BackupSnapshot` + DHCP tek tık dönüş |
| Başlangıç & Görevler | Windows yerel `StartupApproved` + `schtasks` | Otomatik `BackupSnapshot` (kayıt silinmez) |
| Çok-GB Depolama Temizliği | `SHFileOperationW(FOF_ALLOWUNDO)` / `powercfg /h` | Geri Dönüşüm Kutusu + `storage_hibernate` yedeği |
| Teşhis Raporu Dışa Aktarma | Salt-okunur özet + otomatik PII maskeleme | Kullanıcı adı, PC adı, LAN IP, e-posta ve SID maskelenir |

## 3. Windows SmartScreen ve Dosya Doğrulama (SHA-256)
Bağımsız yeni yazılımlarda Authenticode kod imzası (EV/OV sertifika) alınana kadar Windows SmartScreen uyarı gösterebilir. İndirdiğiniz dosyanın değiştirilmediğini doğrulamak için:

```powershell
Get-FileHash .\CoreOptimizer-v0.1.0-win64-portable.exe -Algorithm SHA256
```

Çıkan SHA-256 özetini sürüm sayfasındaki `SHA256SUMS.txt` dosyası ve VirusTotal arama sonucuyla birebir karşılaştırabilirsiniz.

## 4. Tek Komutla Sürüm Paketleme
Geliştiriciler yeni bir dağıtım paketi ve `SHA256SUMS.txt` üretmek için:

```powershell
.\packaging\build-release.ps1
# Kod imzalama sertifikası ile:
.\packaging\build-release.ps1 -SignThumbprint "<CERT_SHA1_THUMBPRINT>"
```

## 5. Sorumluluk Reddi (Disclaimer)
Core Optimizer, [MIT Lisansı](LICENSE) kapsamında herhangi bir garanti verilmeksizin **"olduğu gibi" (as is)** sunulmaktadır.

Uygulama çekirdek sürücüsü kurmaz ve Windows Güç Planı, CPU/GPU voltajı veya BIOS fan eğrileri gibi kritik donanım/sistem ayarlarına dokunmaz; ayrıca sistem değişikliklerinden önce geri alınabilir otomatik yedek alır. Buna rağmen **yazılımın kullanımı tamamen kullanıcının kendi sorumluluğundadır**:

- Değişiklikleri uygulamadan, Geri Dönüşüm Kutusu'nu boşaltmadan veya **Uygulama Kaldırıcı** içinde kalıcı kalıntı silme işlemini onaylamadan önce seçili öğeleri mutlaka gözden geçirin.
- Önemli kişisel dosyalarınızın düzenli yedeğini alın.
- Yürürlükteki yasaların izin verdiği azami ölçüde, geliştiriciler ve katkıda bulunanlar bu yazılımın kullanımından veya hatalı kullanımından doğabilecek veri kaybı, sistem kararsızlığı veya diğer zararlardan sorumlu tutulamaz.
