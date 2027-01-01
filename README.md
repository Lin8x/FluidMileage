<div align="center">

<img src="docs/images/logo.png" width="112" height="112" alt="FluidMileage logo">

# FluidMileage

**Drive. We write it down.**

A free mileage app for work. It counts your miles, leaves out the drives you don't count,<br>and gets everything ready to send to your company in one tap. No account, no ads, no tracking by us.

<a href="https://github.com/Lin8x/FluidMileage/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Lin8x/FluidMileage?label=release&color=ff6d1a&style=for-the-badge"></a> <a href="LICENSE"><img alt="Free and open source" src="https://img.shields.io/badge/free-open%20source-14181d?style=for-the-badge"></a> <a href="https://github.com/Lin8x/FluidMileage/actions/workflows/ci.yml"><img alt="Tests" src="https://img.shields.io/github/actions/workflow/status/Lin8x/FluidMileage/ci.yml?label=tests&style=for-the-badge"></a>

<a href="#android"><img src="docs/images/get-android.svg" height="56" alt="Get it for Android"></a> <a href="#windows"><img src="docs/images/get-windows.svg" height="56" alt="Get it for Windows"></a> <a href="#linux"><img src="docs/images/get-linux.svg" height="56" alt="Get it for Linux"></a>

</div>

<p align="center">
  <img src="docs/images/screenshot-days.png" width="860" alt="A day in FluidMileage on a computer: a dial showing 38.8 miles counted, buttons to copy or export the day, and a list of every stop with the miles between them. The data is made up.">
</p>
<p align="center">
  <img src="docs/images/screenshot-phone-days.png" width="220" alt="The same day on a phone.">
  <img src="docs/images/screenshot-phone-totals.png" width="220" alt="Totals for the last 30 days on a phone, by reason.">
  <img src="docs/images/screenshot-phone-export.png" width="220" alt="Exporting as a file on a phone: Excel, CSV, OpenDocument or a web page.">
  <img src="docs/images/screenshot-phone-dark.png" width="220" alt="A day on a phone in dark colors.">
  <br><sub>Every name and number is made up.</sub>
</p>

# What it does

* **Finds your drives.** On Android, turn it on once. It notices when you drive and when you stop.
* **Knows your places.** Home, offices and job sites, each with its own number and company. Paste a whole list from a spreadsheet, or type an address and pick it.
* **Counts what you want.** Choose if home to work counts, and if work to home counts. Everything says whether it was counted, and why not.
* **Sends in one tap.** Copy a day, a month or a group of trips as text, or export to Excel, CSV, OpenDocument, a web page you can print, and more.
* **Shows totals for any dates**, by reason or by company, with a map of where you drove.
* **Reminds you to send your miles**, every day, week, month, or after a number of miles.
* **Parking, tolls and money back** are there when you turn them on, in many currencies. Miles or kilometers.
* **Everything can be typed in or fixed by hand**, and undone.

> [!NOTE]
> Miles found by a phone are close, not exact, and money shown is a guess. Your company's own numbers decide. FluidMileage isn't tax or legal advice.

# Installation

Every download is on the [releases page](https://github.com/Lin8x/FluidMileage/releases/latest). Want to be sure it's really ours? [Check a download](docs/verify.md).

### Android

Android 8 or newer.

1. On your phone, download [**FluidMileage.apk**](https://github.com/Lin8x/FluidMileage/releases/latest/download/FluidMileage.apk) and open it.
2. If your phone asks, allow your browser to install apps.
3. To find drives by itself, choose **Allow all the time** for location when the app asks.

[<img src="docs/images/get-obtainium.svg" height="48" alt="Get it with Obtainium">](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/Lin8x/FluidMileage)

Some phones stop apps that run in the background. If drives are missing, open **Settings** in the app and let it ignore battery saving.

### Windows

Windows 10 or 11. Download the [**installer**](https://github.com/Lin8x/FluidMileage/releases/latest/download/FluidMileage-windows-x64-setup.exe) and open it. Windows may say it doesn't know the app yet: choose **More info**, then **Run anyway**.

Or in PowerShell (needs [Gpg4win](https://gpg4win.org) or Git, to check the signature):

```powershell
irm https://raw.githubusercontent.com/Lin8x/FluidMileage/main/install.ps1 | iex
```

Also: [MSI for company computers](https://github.com/Lin8x/FluidMileage/releases/latest/download/FluidMileage-windows-x64.msi) · [portable zip](https://github.com/Lin8x/FluidMileage/releases/latest/download/FluidMileage-windows-x64-portable.zip)

### Linux

```sh
curl -fsSL https://raw.githubusercontent.com/Lin8x/FluidMileage/main/install.sh | sh
```

| | 64-bit PC | ARM |
|---|---|---|
| Debian, Ubuntu, Mint | [.deb](https://github.com/Lin8x/FluidMileage/releases/latest/download/FluidMileage-linux-amd64.deb) | [.deb](https://github.com/Lin8x/FluidMileage/releases/latest/download/FluidMileage-linux-arm64.deb) |
| Fedora, openSUSE | [.rpm](https://github.com/Lin8x/FluidMileage/releases/latest/download/FluidMileage-linux-x86_64.rpm) | [.rpm](https://github.com/Lin8x/FluidMileage/releases/latest/download/FluidMileage-linux-aarch64.rpm) |
| Any Linux | [AppImage](https://github.com/Lin8x/FluidMileage/releases/latest/download/FluidMileage-linux-x86_64.AppImage) | [AppImage](https://github.com/Lin8x/FluidMileage/releases/latest/download/FluidMileage-linux-aarch64.AppImage) |

### Phone and computer together

Computers can't find drives by themselves. Make a backup in **Settings** on your phone and bring it back on your computer, or the other way around.

### Coming later

iPhone, Mac, and keeping devices in sync by themselves.

# Private

* Your drives and places stay on your device, in an encrypted file. There's no account and we never get anything.
* The app uses the internet only for these, and only when you use them:

| For | Goes to | What it gets |
|---|---|---|
| Finding an address you type, or naming a stop | [Photon](https://photon.komoot.io) | The words you typed, or that spot |
| "Show streets" on the map (off at first) | [OpenStreetMap](https://www.openstreetmap.org) | The part of the map you look at |
| Exchange rates, when you use other currencies | European Central Bank | Nothing about you |
| New versions, once a day (you can turn it off) | GitHub | Nothing about you |
| "See it in Google Maps" | Google, in your browser | The place or trip you open |

Like any website, they can see your internet address. More in [SECURITY.md](SECURITY.md).

# For developers

```sh
git clone https://github.com/Lin8x/FluidMileage && cd FluidMileage
scripts/setup.sh           # add --android for the phone app
scripts/dev.sh             # the screens with made-up data, at http://localhost:5173
scripts/test.sh --e2e      # every test
scripts/build.sh desktop   # or: android
```

Rust does the work, Svelte draws the screens, Tauri puts them on each device. Start with [docs/architecture.md](docs/architecture.md) and [CONTRIBUTING.md](CONTRIBUTING.md).

# License

[Apache 2.0](LICENSE). Addresses and maps © [OpenStreetMap contributors](https://www.openstreetmap.org/copyright). Letters: Overpass, SIL Open Font License.
