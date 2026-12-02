# SegCut Privacy Policy

**Last updated:** December 2, 2026

SegCut ("we", "our", or "the project") is a browser extension and desktop application that helps users select and download specific video segments from websites.

This Privacy Policy explains what information SegCut accesses, how it is used, and how it is handled.

## 1. Information We Access

Depending on how you use SegCut, the extension may access the following information:

### Website and video information

- Website URLs and page information from tabs where the extension is active.
- Video element information, including video URLs and playback details.
- Network request URLs associated with media resources, such as MP4, WebM, and HLS playlists.
- Video segment start and end times selected by the user.

This information is used to identify video resources and prepare download tasks.

### Cookies and request information

SegCut may access cookies associated with a video resource's website using the browser's cookies API. It may also prepare request headers, such as User-Agent, Referer, Origin, and Cookie headers.

This allows the desktop application to access video resources that require an authenticated or website-specific request.

SegCut does not intentionally collect website passwords or ask users to provide their login credentials.

### Local preferences and temporary data

The extension uses Chrome's local storage to save:

- Websites where SegCut has been enabled or disabled.
- Draft video segment start and end times associated with webpages.

This information is used to preserve your extension preferences and unfinished selections.

## 2. How We Use Information

SegCut uses the information described above only to provide its video-segment downloading functionality, including:

- Detecting video resources on webpages.
- Identifying supported video streams and HLS playlist variants.
- Allowing users to select video segments.
- Preparing the required request information for downloads.
- Sending download tasks to the SegCut desktop application.
- Remembering local extension preferences and segment drafts.

## 3. Communication With the Desktop Application

The SegCut browser extension communicates with the SegCut desktop application through a local WebSocket connection on your own computer:

`ws://127.0.0.1:32510`

This connection is used to transfer video download tasks and related information, such as video URLs, browser tab and frame identifiers, and request headers.

This communication is intended to take place between the browser and the desktop application running on the same device. SegCut does not use this connection to send information to a remote SegCut server.

The desktop application uses the received information to process the requested video download.

## 4. Data Sharing and Sale

SegCut does not sell personal information.

The extension does not intentionally transmit browsing history, cookies, video URLs, or other collected information to a SegCut-operated remote server.

Information required for a download is transferred to the locally running SegCut desktop application as described in this policy.

Please note that the websites you visit may independently collect information according to their own privacy policies.

## 5. Data Storage and Retention

The extension stores its preferences and segment drafts using Chrome's local storage.

Information used to prepare a download is transferred to the desktop application through the local connection. SegCut does not maintain a central cloud account or remote database for this information.

Downloaded video files are saved to the download location configured in the desktop application.

You can remove locally stored extension data by clearing the extension's data through Chrome or uninstalling the extension. You can also delete downloaded files from your device.

## 6. Permissions

SegCut requests browser permissions to provide its functionality:

- **Tabs:** Identify active tabs and communicate with the relevant webpage content scripts.
- **Storage:** Save extension preferences and temporary segment selections.
- **Web Request:** Observe relevant media and network requests to identify video streams.
- **Cookies:** Retrieve cookies associated with video resource URLs when preparing authenticated download requests.
- **Host permissions:** Detect video elements and relevant media requests across websites where the extension operates.

These permissions are used to support the extension's video detection and downloading features.

## 7. Security

SegCut is designed to process download information locally through communication with the desktop application.

However, no software or data transmission method can be guaranteed to be completely secure. Users should keep their browser, operating system, and SegCut installation up to date and install the extension and desktop application only from trusted sources.

## 8. Children's Privacy

SegCut is not specifically designed for children and does not knowingly collect personal information from children.

## 9. Changes to This Policy

This Privacy Policy may be updated as SegCut develops or its functionality changes. Any updated version will be published at the same location with a revised "Last updated" date.

## 10. Contact

For questions, concerns, or requests regarding this Privacy Policy, contact:

**Project:** SegCut  
**Developer:** Madhanmaaz  
**Contact:** madhanmaaz@gmail.com

**Source code:** https://github.com/madhanmaaz/segcut
