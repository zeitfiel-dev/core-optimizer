# Core Optimizer — Code Signing & Setup Release Guide

## 1. Yerel Geliştirici Sertifikası (Hemen Test ve Lokal İmzalama)

1. Yerel RSA-4096 / SHA-256 kod imzalama sertifikasını oluşturun ve genel `.cer` dosyasını dışa aktarın:
   ```powershell
   .\packaging\setup-dev-cert.ps1
   ```
   Bu bilgisayarda Windows'un imzayı **"Geçerli (Valid)"** olarak göstermesi için tek seferlik yönetici onayıyla güven ekleyin:
   ```powershell
   .\packaging\setup-dev-cert.ps1 -TrustLocalMachine
   ```
2. İmzalı kurulum (`setup.exe`) ve taşınabilir (`portable.exe`) paketlerini üretin:
   ```powershell
   .\packaging\build-release.ps1 -AutoDevCert
   ```
   *(Derlemeyi atlayıp mevcut EXE'yi paketlemek için `-SkipBuild` ekleyin.)*

> **Önemli:** Kendi imzalı (self-signed) sertifika yalnızca sertifikanın `.cer` dosyasına güvenen bilgisayarlarda (kendi PC'niz ve test cihazları) geçerli sayılır. İnternetten indiren başka kullanıcıların bilgisayarında SmartScreen "Bilinmeyen Yayımcı" uyarısını ve Defender yanlış pozitiflerini kalıcı olarak kaldırmak için resmi bir Güvenilir Sertifika Otoritesi (CA) sertifikası gerekir.

---

## 2. Resmi Sertifikaya Tek Komutla Geçiş (Dış Kullanıcı Dağıtımı)

Aşağıdaki seçeneklerden birini edindiğinizde `build-release.ps1` scriptini değiştirmeden doğrudan imzalayabilirsiniz:

| Sağlayıcı | Tip | Uygun Olduğu Senaryo |
| :--- | :--- | :--- |
| **Azure Trusted Signing** | Bulut HSM (~$9.99/ay) | Anında SmartScreen itibarı; modern CI/CD ve ticari/bireysel dağıtım |
| **Certum Cloud Code Signing** | Bulut / Open Source (~$30–$100/yıl) | Bireysel geliştiriciler ve açık kaynak projeler için en ekonomik resmi CA |
| **SignPath.io** | Bulut CI (Açık kaynak ücretsiz) | GitHub Actions üzerinden açık kaynak yayınlar |
| **DigiCert / Sectigo / SSL.com** | OV / EV Token veya HSM | Geleneksel kurumsal dağıtım |

### Resmi Sertifika ile Paketleme Komutları

- **Windows Sertifika Deposu / USB Token / Cloud HSM Thumbprint ile:**
  ```powershell
  .\packaging\build-release.ps1 -SignThumbprint "SERTIFIKA_THUMBPRINT_HEX"
  ```
- **PFX Dosyası ile (asla Git'e eklemeyin):**
  ```powershell
  .\packaging\build-release.ps1 -SignPfx "C:\guvenli\coreoptimizer.pfx" -SignPfxPassword "PAROLA"
  ```
- **Ortam Değişkeni ile (CI/CD):**
  `CORE_OPTIMIZER_SIGN_THUMBPRINT` veya `CORE_OPTIMIZER_SIGN_PFX` + `CORE_OPTIMIZER_SIGN_PFX_PASSWORD` tanımlandığında `build-release.ps1` otomatik olarak imzalar.

---

## 3. Üretilen Dağıtım Çıktıları (`dist/v<sürüm>/`)

- `CoreOptimizer-v<sürüm>-win64-setup.exe` — Inno Setup 6 çok dilli (TR / EN / FR / RU) Windows kurulum sihirbazı (içindeki `CoreOptimizer.exe` ve `setup.exe` ayrı ayrı SHA-256 + zaman damgası ile imzalanır)
- `CoreOptimizer-v<sürüm>-win64-portable.exe` — Kurulumsuz tek dosya taşınabilir sürüm (imzalı)
- `CoreOptimizer-v<sürüm>-win64-portable.zip` — Taşınabilir ZIP arşivi
- `SHA256SUMS.txt` ve `RELEASE_NOTES.md` — Doğrulama özetleri
