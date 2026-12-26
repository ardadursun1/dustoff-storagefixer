import { createContext, useContext } from "react";

export type Locale = "tr" | "en";

const LOCALE_STORAGE_KEY = "dustoff.locale";

export const translations = {
  tr: {
    // Sidebar
    "nav.tools": "Araçlar",
    "nav.analyzer": "Disk Analizi",
    "nav.quickClean": "Hızlı Temizlik",
    "nav.largeFiles": "Büyük Dosyalar",
    "nav.duplicates": "Yinelenenler",
    "nav.quickLocations": "Hızlı Konumlar",
    "nav.settings": "Ayarlar",
    "quick.home": "Ana Dizin",
    "quick.downloads": "İndirilenler",

    // TopBar
    "topbar.pickFolder": "Klasör Seç",
    "topbar.scan": "Tara",
    "topbar.scanning": "Taranıyor...",
    "topbar.cancel": "İptal",
    "topbar.toggleTheme": "Temayı değiştir",

    // Common
    "common.filterPlaceholder": "Filtrele...",
    "common.clearFilter": "Filtreyi temizle",
    "common.selectAll": "Tümünü seç",
    "common.unitItem": "öğe",
    "common.unitFile": "dosya",
    "common.unitGroup": "grup",
    "common.revealInExplorer": "Gezginde Göster",
    "common.sendToTrash": "Çöp Kutusu'na Gönder",
    "common.permanentDelete": "Kalıcı Sil",
    "common.cancel": "İptal",
    "common.clear": "Temizle",
    "common.save": "Kaydet",
    "common.other": "Diğer",
    "common.sortAsc": "Artan sıralama",
    "common.sortDesc": "Azalan sıralama",

    // Action Footer
    "footer.selectPrompt": "Silmek için listeden öğe seçin",
    "footer.selected": "Seçili:",
    "footer.reclaim": "Açılacak alan:",

    // Disk Analyzer
    "analyzer.total": "Toplam:",
    "analyzer.items": "Öğe:",
    "analyzer.files": "Dosya:",
    "analyzer.errors": "{count} erişim hatası",
    "analyzer.errorsTooltip": "İzin veya okuma hatası nedeniyle atlanan öğe sayısı",
    "analyzer.loading": "Dizin analiz ediliyor...",
    "analyzer.empty": "Bu klasörde gösterilecek öğe bulunamadı.",
    "analyzer.colName": "Ad",
    "analyzer.colDistribution": "Dağılım",
    "analyzer.colSize": "Boyut",
    "analyzer.colFiles": "Dosya",
    "analyzer.colDate": "Tarih",
    "analyzer.viewBar": "Çubuk",
    "analyzer.viewChart": "Grafik",
    "analyzer.itemCount": "{count} öğe",
    "analyzer.drillDownHint": "Klasörün içine girmek için tıklayın",

    // Quick Clean
    "clean.includeSystem": "Sistem Önbelleklerini Dahil Et",
    "clean.found": "Bulunan:",
    "clean.total": "Toplam:",
    "clean.loading": "Geliştirici artıkları taranıyor...",
    "clean.empty": "Temizlenebilir geliştirici artığı bulunamadı.",
    "clean.colEcosystem": "Ekosistem",
    "clean.colSize": "Boyut",
    "clean.colModified": "Son Değiş.",
    "clean.colPath": "Yol",

    // Large Files
    "large.min": "Minimum:",
    "large.found": "Bulunan:",
    "large.total": "Toplam:",
    "large.loading": "Büyük dosyalar aranıyor...",
    "large.empty": "Seçilen eşiğin üzerinde dosya bulunamadı.",
    "large.colName": "Ad",
    "large.colExt": "Uzantı",
    "large.colSize": "Boyut",
    "large.colDate": "Tarih",
    "large.colPath": "Dosya Yolu",

    // Duplicates
    "dup.min": "Minimum:",
    "dup.autoSelect": "Kopyaları Otomatik Seç",
    "dup.autoSelectTitle": "Her gruptaki en eski dosyayı koruyup diğer kopyaları seçer",
    "dup.groups": "Grup:",
    "dup.copies": "Kopya:",
    "dup.reclaimable": "Kazanılabilir:",
    "dup.loading": "Yinelenen dosyalar aranıyor (boyut + BLAKE3)...",
    "dup.empty": "Yinelenen dosya bulunamadı.",
    "dup.emptyFiltered": "Arama filtresiyle eşleşen grup yok.",
    "dup.copyCount": "{count} kopya",
    "dup.wasted": "Kazanım:",
    "dup.allSelectedWarning": "Dikkat: Tüm kopyalar seçili",
    "dup.original": "Orijinal",

    // Confirm Delete Modal
    "modal.titlePermanent": "Kalıcı Silmeyi Onayla",
    "modal.titleTrash": "Çöp Kutusuna Taşımayı Onayla",
    "modal.descPermanent": "Seçili {count} öğe ({size}) diskten kalıcı olarak silinecektir. Bu işlem geri alınamaz!",
    "modal.descTrash": "Seçili {count} öğe ({size}) işletim sisteminin Çöp Kutusu'na taşınacaktır.",
    "modal.confirmPermanent": "Kalıcı Olarak Sil",
    "modal.confirmTrash": "Çöp Kutusuna Taşı",

    // Delete Result Banner
    "banner.summary": "{count} öğe temizlendi — {size} alan açıldı",
    "banner.modePermanent": "(kalıcı)",
    "banner.modeTrash": "(Çöp Kutusu)",
    "banner.moreErrors": "... ve {count} hata daha",
    "banner.dismiss": "Bildirimi kapat",

    // Settings
    "settings.title": "Ayarlar",
    "settings.subtitle": "Görünüm, dil ve kalıcı dustoff.toml yapılandırması",
    "settings.appearance": "Görünüm & Dil",
    "settings.language": "Dil",
    "settings.theme": "Tema",
    "settings.themeDark": "Koyu",
    "settings.themeLight": "Açık",
    "settings.defaultPath": "Varsayılan Tarama Dizini",
    "settings.defaultPathPlaceholder": "Örn. C:\\dev (boşsa kullanıcı ana dizini kullanılır)",
    "settings.ignorePaths": "Hariç Tutulan Klasörler",
    "settings.ignoreEmpty": "Henüz hariç tutulan klasör eklenmedi.",
    "settings.addFolder": "Klasör Ekle",
    "settings.removeFolder": "Klasörü kaldır",
    "settings.minAge": "Minimum Proje Yaşı (gün)",
    "settings.minAgePlaceholder": "Boş bırakılırsa tüm projeler taranır",
    "settings.configFile": "Yapılandırma dosyası:",
    "settings.saved": "Ayarlar kaydedildi.",
    "settings.loading": "Ayarlar yükleniyor...",
  },
  en: {
    // Sidebar
    "nav.tools": "Tools",
    "nav.analyzer": "Disk Analyzer",
    "nav.quickClean": "Quick Clean",
    "nav.largeFiles": "Large Files",
    "nav.duplicates": "Duplicates",
    "nav.quickLocations": "Quick Locations",
    "nav.settings": "Settings",
    "quick.home": "Home",
    "quick.downloads": "Downloads",

    // TopBar
    "topbar.pickFolder": "Choose Folder",
    "topbar.scan": "Scan",
    "topbar.scanning": "Scanning...",
    "topbar.cancel": "Cancel",
    "topbar.toggleTheme": "Toggle theme",

    // Common
    "common.filterPlaceholder": "Filter...",
    "common.clearFilter": "Clear filter",
    "common.selectAll": "Select all",
    "common.unitItem": "items",
    "common.unitFile": "files",
    "common.unitGroup": "groups",
    "common.revealInExplorer": "Reveal in Explorer",
    "common.sendToTrash": "Move to Trash",
    "common.permanentDelete": "Delete Permanently",
    "common.cancel": "Cancel",
    "common.clear": "Clear",
    "common.save": "Save",
    "common.other": "Other",
    "common.sortAsc": "Sorted ascending",
    "common.sortDesc": "Sorted descending",

    // Action Footer
    "footer.selectPrompt": "Select items from the list to delete",
    "footer.selected": "Selected:",
    "footer.reclaim": "Reclaimable:",

    // Disk Analyzer
    "analyzer.total": "Total:",
    "analyzer.items": "Items:",
    "analyzer.files": "Files:",
    "analyzer.errors": "{count} access error(s)",
    "analyzer.errorsTooltip": "Entries skipped due to permission or read errors",
    "analyzer.loading": "Analyzing directory...",
    "analyzer.empty": "No items to display in this folder.",
    "analyzer.colName": "Name",
    "analyzer.colDistribution": "Distribution",
    "analyzer.colSize": "Size",
    "analyzer.colFiles": "Files",
    "analyzer.colDate": "Modified",
    "analyzer.viewBar": "Bar",
    "analyzer.viewChart": "Chart",
    "analyzer.itemCount": "{count} items",
    "analyzer.drillDownHint": "Click to open folder",

    // Quick Clean
    "clean.includeSystem": "Include System Caches",
    "clean.found": "Found:",
    "clean.total": "Total:",
    "clean.loading": "Scanning developer artifacts...",
    "clean.empty": "No cleanable developer artifacts found.",
    "clean.colEcosystem": "Ecosystem",
    "clean.colSize": "Size",
    "clean.colModified": "Modified",
    "clean.colPath": "Path",

    // Large Files
    "large.min": "Minimum:",
    "large.found": "Found:",
    "large.total": "Total:",
    "large.loading": "Searching for large files...",
    "large.empty": "No files found above the selected threshold.",
    "large.colName": "Name",
    "large.colExt": "Ext",
    "large.colSize": "Size",
    "large.colDate": "Modified",
    "large.colPath": "File Path",

    // Duplicates
    "dup.min": "Minimum:",
    "dup.autoSelect": "Auto-Select Copies",
    "dup.autoSelectTitle": "Keep the oldest file in each group and select remaining copies",
    "dup.groups": "Groups:",
    "dup.copies": "Copies:",
    "dup.reclaimable": "Reclaimable:",
    "dup.loading": "Searching for duplicates (size + BLAKE3)...",
    "dup.empty": "No duplicate files found.",
    "dup.emptyFiltered": "No groups match the current filter.",
    "dup.copyCount": "{count} copies",
    "dup.wasted": "Wasted:",
    "dup.allSelectedWarning": "Warning: All copies selected",
    "dup.original": "Original",

    // Confirm Delete Modal
    "modal.titlePermanent": "Confirm Permanent Deletion",
    "modal.titleTrash": "Confirm Move to Trash",
    "modal.descPermanent": "Selected {count} item(s) ({size}) will be permanently deleted from disk. This cannot be undone!",
    "modal.descTrash": "Selected {count} item(s) ({size}) will be moved to the OS Trash.",
    "modal.confirmPermanent": "Delete Permanently",
    "modal.confirmTrash": "Move to Trash",

    // Delete Result Banner
    "banner.summary": "Cleaned {count} item(s) — reclaimed {size}",
    "banner.modePermanent": "(permanent)",
    "banner.modeTrash": "(Trash)",
    "banner.moreErrors": "... and {count} more error(s)",
    "banner.dismiss": "Dismiss notification",

    // Settings
    "settings.title": "Settings",
    "settings.subtitle": "Appearance, language, and persistent dustoff.toml configuration",
    "settings.appearance": "Appearance & Language",
    "settings.language": "Language",
    "settings.theme": "Theme",
    "settings.themeDark": "Dark",
    "settings.themeLight": "Light",
    "settings.defaultPath": "Default Scan Directory",
    "settings.defaultPathPlaceholder": "e.g. C:\\dev (defaults to user home if empty)",
    "settings.ignorePaths": "Ignored Folders",
    "settings.ignoreEmpty": "No ignored folders added yet.",
    "settings.addFolder": "Add Folder",
    "settings.removeFolder": "Remove folder",
    "settings.minAge": "Minimum Project Age (days)",
    "settings.minAgePlaceholder": "Leave empty to scan all projects",
    "settings.configFile": "Config file:",
    "settings.saved": "Settings saved.",
    "settings.loading": "Loading settings...",
  },
} as const;

export type TranslationKey = keyof typeof translations.tr;

export function getStoredLocale(): Locale {
  try {
    const saved = window.localStorage.getItem(LOCALE_STORAGE_KEY);
    return saved === "en" ? "en" : "tr";
  } catch {
    return "tr";
  }
}

export function setStoredLocale(locale: Locale): void {
  try {
    window.localStorage.setItem(LOCALE_STORAGE_KEY, locale);
  } catch {
    // ignore storage errors
  }
}

export function createTranslator(locale: Locale) {
  const dict = translations[locale];
  return (key: TranslationKey, params?: Record<string, string | number>): string => {
    let text: string = dict[key];
    if (params) {
      for (const [k, v] of Object.entries(params)) {
        text = text.replace(`{${k}}`, String(v));
      }
    }
    return text;
  };
}

export interface I18nContextValue {
  locale: Locale;
  setLocale: (locale: Locale) => void;
  t: (key: TranslationKey, params?: Record<string, string | number>) => string;
}

export const I18nContext = createContext<I18nContextValue>({
  locale: "tr",
  setLocale: () => {},
  t: createTranslator("tr"),
});

export function useI18n(): I18nContextValue {
  return useContext(I18nContext);
}
