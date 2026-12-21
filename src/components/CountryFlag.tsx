import React from "react";
import { Globe } from "lucide-react";

const COUNTRY_KEYWORDS: Array<[RegExp, string]> = [
  [/\b(netherlands|holland|amsterdam|нидерланд|голланди)/i, "NL"],
  [/\b(germany|frankfurt|berlin|munich|германи|франкфурт)/i, "DE"],
  [/\b(poland|warsaw|польш|варшав)/i, "PL"],
  [/\b(lithuania|vilnius|литв|вильнюс)/i, "LT"],
  [/\b(estonia|tallinn|эстони|таллин)/i, "EE"],
  [/\b(finland|helsinki|финлянди|хельсинк)/i, "FI"],
  [/\b(latvia|riga|латви|риг)/i, "LV"],
  [/\b(sweden|stockholm|швеци|стокгольм)/i, "SE"],
  [/\b(norway|oslo|норвеги|осло)/i, "NO"],
  [/\b(united states|usa|america|new york|dallas|miami|los angeles|сша|америк)/i, "US"],
  [/\b(united kingdom|britain|london|великобритани|лондон|англи)/i, "GB"],
  [/\b(france|paris|франци|париж)/i, "FR"],
  [/\b(russia|moscow|spb|росси|москв)/i, "RU"],
  [/\b(ukraine|kyiv|украин|киев)/i, "UA"],
  [/\b(kazakhstan|almaty|astana|казахстан|алмат)/i, "KZ"],
  [/\b(turkey|istanbul|турци|стамбул)/i, "TR"],
  [/\b(switzerland|zurich|швейцари|цюрих)/i, "CH"],
  [/\b(austria|vienna|австри|вен)/i, "AT"],
  [/\b(czech|prague|чехи|праг)/i, "CZ"],
  [/\b(italy|milan|rome|итали|милан)/i, "IT"],
  [/\b(spain|madrid|испани|мадрид)/i, "ES"],
  [/\b(canada|toronto|канад)/i, "CA"],
  [/\b(japan|tokyo|япони|токио)/i, "JP"],
  [/\b(singapore|сингапур)/i, "SG"],
  [/\b(hong\s?kong|гонконг)/i, "HK"],
  [/\b(ireland|dublin|ирланди)/i, "IE"],
  [/\b(belgium|brussels|бельги)/i, "BE"],
  [/\b(denmark|copenhagen|дани)/i, "DK"],
  [/\b(hungary|budapest|венгри)/i, "HU"],
  [/\b(bulgaria|sofia|болгари)/i, "BG"],
  [/\b(romania|bucharest|румыни)/i, "RO"],
  [/\b(moldova|молдов)/i, "MD"],
  [/\b(serbia|belgrade|серби)/i, "RS"],
  [/\b(israel|tel aviv|израил)/i, "IL"],
  [/\b(uae|dubai|оаэ|дуба)/i, "AE"],
  [/\b(korea|seoul|коре)/i, "KR"],
  [/\b(india|инди)/i, "IN"],
  [/\b(brazil|бразили)/i, "BR"],
  [/\b(albania|tirana|албани|тиран)/i, "AL"],
  [/\b(georgia|tbilisi|грузи|тбилис)/i, "GE"],
  [/\b(armenia|yerevan|армени|ереван)/i, "AM"],
  [/\b(azerbaijan|baku|азербайджан|баку)/i, "AZ"],
  [/\b(belarus|minsk|беларус|белорус|минск)/i, "BY"],
  [/\b(portugal|lisbon|португали|лиссабон)/i, "PT"],
  [/\b(greece|athens|греци|афин)/i, "GR"],
  [/\b(slovakia|bratislava|словаки|братислав)/i, "SK"],
  [/\b(croatia|zagreb|хорвати|загреб)/i, "HR"],
  [/\b(slovenia|словени)/i, "SI"],
  [/\b(luxembourg|люксембург)/i, "LU"],
  [/\b(iceland|исланди)/i, "IS"],
  [/\b(cyprus|кипр)/i, "CY"],
  [/\b(australia|sydney|австрали|сидней)/i, "AU"],
  [/\b(mexico|мексик)/i, "MX"],
  [/\b(argentina|аргентин)/i, "AR"],
  [/\b(china|китай)/i, "CN"],
  [/\b(thailand|таиланд)/i, "TH"],
  [/\b(vietnam|вьетнам)/i, "VN"],
  [/\b(indonesia|индонези)/i, "ID"],
];

export function parseCountryFromName(rawName: string): {
  code: string | null;
  cleanName: string;
} {
  let code: string | null = null;
  let cleanName = rawName.trim();

  const flagRegex = /[\u{1F1E6}-\u{1F1FF}]{2}/gu;
  const match = cleanName.match(flagRegex);
  if (match && match[0]) {
    const cps = [...match[0]].map((c) => c.codePointAt(0)! - 0x1f1e6 + 65);
    if (cps.length === 2) {
      code = String.fromCharCode(cps[0], cps[1]);
    }
    cleanName = cleanName.replace(flagRegex, "").replace(/\s{2,}/g, " ").trim();
  }

  if (!code) {
    for (const [re, iso] of COUNTRY_KEYWORDS) {
      if (re.test(cleanName)) {
        code = iso;
        break;
      }
    }
  }

  return { code, cleanName: cleanName || rawName };
}

function renderFlagSvg(code: string): React.ReactNode {
  switch (code) {

    case "NL":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#AE1C28" />
          <rect width="32" height="10.7" y="10.7" fill="#FFFFFF" />
          <rect width="32" height="10.7" y="21.3" fill="#21468B" />
        </>
      );
    case "DE":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#18181B" />
          <rect width="32" height="10.7" y="10.7" fill="#DD0000" />
          <rect width="32" height="10.7" y="21.3" fill="#FFCE00" />
        </>
      );
    case "EE":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#0072CE" />
          <rect width="32" height="10.7" y="10.7" fill="#111111" />
          <rect width="32" height="10.7" y="21.3" fill="#FFFFFF" />
        </>
      );
    case "LT":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#FDB913" />
          <rect width="32" height="10.7" y="10.7" fill="#006A44" />
          <rect width="32" height="10.7" y="21.3" fill="#C1272D" />
        </>
      );
    case "RU":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#FFFFFF" />
          <rect width="32" height="10.7" y="10.7" fill="#0039A6" />
          <rect width="32" height="10.7" y="21.3" fill="#D52B1E" />
        </>
      );
    case "AT":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#ED2939" />
          <rect width="32" height="10.7" y="10.7" fill="#FFFFFF" />
          <rect width="32" height="10.7" y="21.3" fill="#ED2939" />
        </>
      );
    case "HU":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#CE2939" />
          <rect width="32" height="10.7" y="10.7" fill="#FFFFFF" />
          <rect width="32" height="10.7" y="21.3" fill="#477050" />
        </>
      );
    case "BG":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#FFFFFF" />
          <rect width="32" height="10.7" y="10.7" fill="#00966E" />
          <rect width="32" height="10.7" y="21.3" fill="#D62612" />
        </>
      );
    case "RS":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#C6363C" />
          <rect width="32" height="10.7" y="10.7" fill="#0C4076" />
          <rect width="32" height="10.7" y="21.3" fill="#FFFFFF" />
        </>
      );
    case "LV":
      return (
        <>
          <rect width="32" height="12.5" y="0" fill="#9E3039" />
          <rect width="32" height="7" y="12.5" fill="#FFFFFF" />
          <rect width="32" height="12.5" y="19.5" fill="#9E3039" />
        </>
      );
    case "ES":
      return (
        <>
          <rect width="32" height="8" y="0" fill="#AA151B" />
          <rect width="32" height="16" y="8" fill="#F1BF00" />
          <rect width="32" height="8" y="24" fill="#AA151B" />
        </>
      );

    case "PL":
      return (
        <>
          <rect width="32" height="16" y="0" fill="#FFFFFF" />
          <rect width="32" height="16" y="16" fill="#DC143C" />
        </>
      );
    case "UA":
      return (
        <>
          <rect width="32" height="16" y="0" fill="#0057B7" />
          <rect width="32" height="16" y="16" fill="#FFD700" />
        </>
      );
    case "SG":
      return (
        <>
          <rect width="32" height="16" y="0" fill="#EF3340" />
          <rect width="32" height="16" y="16" fill="#FFFFFF" />
          <circle cx="10.5" cy="8.5" r="4" fill="#FFFFFF" />
          <circle cx="12" cy="8.5" r="3.4" fill="#EF3340" />
        </>
      );

    case "FR":
      return (
        <>
          <rect width="10.7" height="32" x="0" fill="#002395" />
          <rect width="10.7" height="32" x="10.7" fill="#FFFFFF" />
          <rect width="10.7" height="32" x="21.3" fill="#ED2939" />
        </>
      );
    case "IT":
      return (
        <>
          <rect width="10.7" height="32" x="0" fill="#009246" />
          <rect width="10.7" height="32" x="10.7" fill="#FFFFFF" />
          <rect width="10.7" height="32" x="21.3" fill="#CE2B37" />
        </>
      );
    case "BE":
      return (
        <>
          <rect width="10.7" height="32" x="0" fill="#18181B" />
          <rect width="10.7" height="32" x="10.7" fill="#FAE042" />
          <rect width="10.7" height="32" x="21.3" fill="#ED2939" />
        </>
      );
    case "IE":
      return (
        <>
          <rect width="10.7" height="32" x="0" fill="#169B62" />
          <rect width="10.7" height="32" x="10.7" fill="#FFFFFF" />
          <rect width="10.7" height="32" x="21.3" fill="#FF883E" />
        </>
      );
    case "RO":
    case "MD":
      return (
        <>
          <rect width="10.7" height="32" x="0" fill="#002B7F" />
          <rect width="10.7" height="32" x="10.7" fill="#FCD116" />
          <rect width="10.7" height="32" x="21.3" fill="#CE1126" />
        </>
      );

    case "FI":
      return (
        <>
          <rect width="32" height="32" fill="#FFFFFF" />
          <rect width="6" height="32" x="9" fill="#003580" />
          <rect width="32" height="6" y="13" fill="#003580" />
        </>
      );
    case "SE":
      return (
        <>
          <rect width="32" height="32" fill="#006AA7" />
          <rect width="5.5" height="32" x="9.5" fill="#FECC02" />
          <rect width="32" height="5.5" y="13.25" fill="#FECC02" />
        </>
      );
    case "NO":
      return (
        <>
          <rect width="32" height="32" fill="#BA0C2F" />
          <rect width="8" height="32" x="8" fill="#FFFFFF" />
          <rect width="32" height="8" y="12" fill="#FFFFFF" />
          <rect width="4.5" height="32" x="9.75" fill="#00205B" />
          <rect width="32" height="4.5" y="13.75" fill="#00205B" />
        </>
      );
    case "DK":
      return (
        <>
          <rect width="32" height="32" fill="#C8102E" />
          <rect width="5" height="32" x="9.5" fill="#FFFFFF" />
          <rect width="32" height="5" y="13.5" fill="#FFFFFF" />
        </>
      );

    case "CZ":
      return (
        <>
          <rect width="32" height="16" y="0" fill="#FFFFFF" />
          <rect width="32" height="16" y="16" fill="#D7141A" />
          <polygon points="0,0 16,16 0,32" fill="#11457E" />
        </>
      );
    case "CH":
      return (
        <>
          <rect width="32" height="32" fill="#D52B1E" />
          <rect width="16" height="5.5" x="8" y="13.25" fill="#FFFFFF" />
          <rect width="5.5" height="16" x="13.25" y="8" fill="#FFFFFF" />
        </>
      );
    case "TR":
      return (
        <>
          <rect width="32" height="32" fill="#E30A17" />
          <circle cx="13.5" cy="16" r="6.5" fill="#FFFFFF" />
          <circle cx="15.3" cy="16" r="5.2" fill="#E30A17" />
          <circle cx="20.5" cy="16" r="2" fill="#FFFFFF" />
        </>
      );
    case "JP":
      return (
        <>
          <rect width="32" height="32" fill="#FFFFFF" />
          <circle cx="16" cy="16" r="7.5" fill="#BC002D" />
        </>
      );
    case "US":
      return (
        <>
          <rect width="32" height="32" fill="#FFFFFF" />
          {[0, 5.4, 10.8, 16.2, 21.6, 27].map((y) => (
            <rect key={y} width="32" height="2.7" y={y} fill="#B22234" />
          ))}
          <rect width="15" height="16.2" x="0" y="0" fill="#3C3B6E" />
        </>
      );
    case "GB":
      return (
        <>
          <rect width="32" height="32" fill="#012169" />
          <path d="M0,0 L32,32 M32,0 L0,32" stroke="#FFFFFF" strokeWidth="6" />
          <path d="M0,0 L32,32 M32,0 L0,32" stroke="#C8102E" strokeWidth="2.5" />
          <rect width="8" height="32" x="12" fill="#FFFFFF" />
          <rect width="32" height="8" y="12" fill="#FFFFFF" />
          <rect width="4.5" height="32" x="13.75" fill="#C8102E" />
          <rect width="32" height="4.5" y="13.75" fill="#C8102E" />
        </>
      );
    case "CA":
      return (
        <>
          <rect width="8.5" height="32" x="0" fill="#D80621" />
          <rect width="15" height="32" x="8.5" fill="#FFFFFF" />
          <rect width="8.5" height="32" x="23.5" fill="#D80621" />
          <circle cx="16" cy="16" r="4" fill="#D80621" />
        </>
      );
    case "KZ":
      return (
        <>
          <rect width="32" height="32" fill="#00AFCA" />
          <circle cx="16" cy="15" r="5" fill="#FEC50C" />
        </>
      );
    case "AE":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#00732F" />
          <rect width="32" height="10.7" y="10.7" fill="#FFFFFF" />
          <rect width="32" height="10.7" y="21.3" fill="#111111" />
          <rect width="9" height="32" x="0" fill="#FF0000" />
        </>
      );
    case "IL":
      return (
        <>
          <rect width="32" height="32" fill="#FFFFFF" />
          <rect width="32" height="4" y="4.5" fill="#0038B8" />
          <rect width="32" height="4" y="23.5" fill="#0038B8" />
          <circle cx="16" cy="16" r="3.5" fill="none" stroke="#0038B8" strokeWidth="1.6" />
        </>
      );
    case "HK":
      return (
        <>
          <rect width="32" height="32" fill="#DE2910" />
          <circle cx="16" cy="16" r="5" fill="#FFFFFF" opacity="0.9" />
        </>
      );
    case "KR":
      return (
        <>
          <rect width="32" height="32" fill="#FFFFFF" />
          <path d="M10,16 A6,6 0 0,1 22,16 Z" fill="#CD2E3A" />
          <path d="M10,16 A6,6 0 0,0 22,16 Z" fill="#0047A0" />
        </>
      );
    case "IN":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#FF9933" />
          <rect width="32" height="10.7" y="10.7" fill="#FFFFFF" />
          <rect width="32" height="10.7" y="21.3" fill="#138808" />
          <circle cx="16" cy="16" r="3" fill="#000080" />
        </>
      );
    case "BR":
      return (
        <>
          <rect width="32" height="32" fill="#009C3B" />
          <polygon points="16,6 27,16 16,26 5,16" fill="#FFDF00" />
          <circle cx="16" cy="16" r="4.5" fill="#002776" />
        </>
      );
    case "AL":
      return (
        <>
          <rect width="32" height="32" fill="#E41E20" />
          <path
            d="M16,9 L14,11 L11,10 L12.5,13 L9,14 L13,16 L11,20 L14.5,18.5 L16,23 L17.5,18.5 L21,20 L19,16 L23,14 L19.5,13 L21,10 L18,11 Z"
            fill="#111111"
          />
        </>
      );
    case "AM":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#D90012" />
          <rect width="32" height="10.7" y="10.7" fill="#0033A0" />
          <rect width="32" height="10.7" y="21.3" fill="#F2A800" />
        </>
      );
    case "AZ":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#00B5E2" />
          <rect width="32" height="10.7" y="10.7" fill="#EF3340" />
          <rect width="32" height="10.7" y="21.3" fill="#509E2F" />
          <circle cx="15.5" cy="16" r="3" fill="#FFFFFF" />
          <circle cx="16.4" cy="16" r="2.4" fill="#EF3340" />
        </>
      );
    case "BY":
      return (
        <>
          <rect width="32" height="21" y="0" fill="#C8313E" />
          <rect width="32" height="11" y="21" fill="#4AA657" />
          <rect width="6" height="32" x="0" fill="#FFFFFF" />
          <rect width="2" height="32" x="2" fill="#C8313E" opacity="0.7" />
        </>
      );
    case "GE":
      return (
        <>
          <rect width="32" height="32" fill="#FFFFFF" />
          <rect width="5" height="32" x="13.5" fill="#FF0000" />
          <rect width="32" height="5" y="13.5" fill="#FF0000" />
          <rect width="2" height="6" x="6" y="4" fill="#FF0000" />
          <rect width="6" height="2" x="4" y="6" fill="#FF0000" />
          <rect width="2" height="6" x="24" y="4" fill="#FF0000" />
          <rect width="6" height="2" x="22" y="6" fill="#FF0000" />
          <rect width="2" height="6" x="6" y="22" fill="#FF0000" />
          <rect width="6" height="2" x="4" y="24" fill="#FF0000" />
          <rect width="2" height="6" x="24" y="22" fill="#FF0000" />
          <rect width="6" height="2" x="22" y="24" fill="#FF0000" />
        </>
      );
    case "PT":
      return (
        <>
          <rect width="12" height="32" x="0" fill="#006600" />
          <rect width="20" height="32" x="12" fill="#FF0000" />
          <circle cx="12" cy="16" r="4.5" fill="#FFCC00" />
        </>
      );
    case "GR":
      return (
        <>
          <rect width="32" height="32" fill="#0D5EAF" />
          {[3.5, 10.6, 17.7, 24.8].map((y) => (
            <rect key={y} width="32" height="3.5" y={y} fill="#FFFFFF" />
          ))}
          <rect width="15" height="15" x="0" y="0" fill="#0D5EAF" />
          <rect width="3.5" height="15" x="5.75" y="0" fill="#FFFFFF" />
          <rect width="15" height="3.5" x="0" y="5.75" fill="#FFFFFF" />
        </>
      );
    case "LU":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#ED2939" />
          <rect width="32" height="10.7" y="10.7" fill="#FFFFFF" />
          <rect width="32" height="10.7" y="21.3" fill="#00A1DE" />
        </>
      );
    case "IS":
      return (
        <>
          <rect width="32" height="32" fill="#02529C" />
          <rect width="7" height="32" x="8.5" fill="#FFFFFF" />
          <rect width="32" height="7" y="12.5" fill="#FFFFFF" />
          <rect width="3.5" height="32" x="10.25" fill="#DC1E35" />
          <rect width="32" height="3.5" y="14.25" fill="#DC1E35" />
        </>
      );
    case "HR":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#FF0000" />
          <rect width="32" height="10.7" y="10.7" fill="#FFFFFF" />
          <rect width="32" height="10.7" y="21.3" fill="#171796" />
        </>
      );
    case "SK":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#FFFFFF" />
          <rect width="32" height="10.7" y="10.7" fill="#0B4EA2" />
          <rect width="32" height="10.7" y="21.3" fill="#EE1C25" />
        </>
      );
    case "SI":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#FFFFFF" />
          <rect width="32" height="10.7" y="10.7" fill="#005DA4" />
          <rect width="32" height="10.7" y="21.3" fill="#ED1C24" />
        </>
      );
    case "CY":
      return (
        <>
          <rect width="32" height="32" fill="#FFFFFF" />
          <ellipse cx="16" cy="15" rx="7.5" ry="4" fill="#D57800" />
          <path d="M9,22 Q16,25 23,22" fill="none" stroke="#4E5B31" strokeWidth="2" />
        </>
      );
    case "AU":
      return (
        <>
          <rect width="32" height="32" fill="#00008B" />
          <rect width="14" height="14" x="0" y="0" fill="#012169" />
          <path d="M0,0 L14,14 M14,0 L0,14" stroke="#FFFFFF" strokeWidth="2.5" />
          <rect width="3.5" height="14" x="5.25" fill="#FFFFFF" />
          <rect width="14" height="3.5" y="5.25" fill="#FFFFFF" />
          <rect width="1.8" height="14" x="6.1" fill="#C8102E" />
          <rect width="14" height="1.8" y="6.1" fill="#C8102E" />
          <circle cx="22" cy="10" r="1.5" fill="#FFFFFF" />
          <circle cx="24" cy="18" r="1.5" fill="#FFFFFF" />
          <circle cx="19" cy="22" r="1.5" fill="#FFFFFF" />
        </>
      );
    case "CN":
      return (
        <>
          <rect width="32" height="32" fill="#DE2910" />
          <circle cx="10" cy="11" r="3.5" fill="#FFDE00" />
          <circle cx="16" cy="7" r="1.1" fill="#FFDE00" />
          <circle cx="18" cy="10" r="1.1" fill="#FFDE00" />
          <circle cx="18" cy="13.5" r="1.1" fill="#FFDE00" />
        </>
      );
    case "TH":
      return (
        <>
          <rect width="32" height="5.3" y="0" fill="#A51931" />
          <rect width="32" height="5.3" y="5.3" fill="#F4F5F8" />
          <rect width="32" height="10.7" y="10.6" fill="#2D2A4A" />
          <rect width="32" height="5.3" y="21.3" fill="#F4F5F8" />
          <rect width="32" height="5.4" y="26.6" fill="#A51931" />
        </>
      );
    case "VN":
      return (
        <>
          <rect width="32" height="32" fill="#DA251D" />
          <polygon points="16,9 17.9,14.2 23.4,14.2 18.9,17.4 20.6,22.6 16,19.4 11.4,22.6 13.1,17.4 8.6,14.2 14.1,14.2" fill="#FFFF00" />
        </>
      );
    case "ID":
      return (
        <>
          <rect width="32" height="16" y="0" fill="#CE1126" />
          <rect width="32" height="16" y="16" fill="#FFFFFF" />
        </>
      );
    case "MX":
      return (
        <>
          <rect width="10.7" height="32" x="0" fill="#006847" />
          <rect width="10.7" height="32" x="10.7" fill="#FFFFFF" />
          <rect width="10.7" height="32" x="21.3" fill="#CE1126" />
          <circle cx="16" cy="16" r="2.6" fill="#8C5A2B" />
        </>
      );
    case "AR":
      return (
        <>
          <rect width="32" height="10.7" y="0" fill="#74ACDF" />
          <rect width="32" height="10.7" y="10.7" fill="#FFFFFF" />
          <rect width="32" height="10.7" y="21.3" fill="#74ACDF" />
          <circle cx="16" cy="16" r="3" fill="#F6B40E" />
        </>
      );
    default:
      return null;
  }
}

interface CountryFlagProps {
  code: string | null;
  size?: number;
  selected?: boolean;
}

export const CountryFlag: React.FC<CountryFlagProps> = React.memo(
  ({ code, size = 28, selected = false }) => {
    const svgContent = code ? renderFlagSvg(code) : null;

    return (
      <div
        style={{ width: size, height: size }}
        className={`relative rounded-full overflow-hidden shrink-0 flex items-center justify-center transition-all duration-200 ${
          selected
            ? "ring-2 ring-[#0A84FF] ring-offset-2 ring-offset-[#111114]"
            : "ring-1 ring-white/15"
        } ${!svgContent ? "bg-white/[0.07]" : ""}`}
      >
        {svgContent ? (
          <svg viewBox="0 0 32 32" className="w-full h-full block">
            {svgContent}
          </svg>
        ) : code ? (
          <span className="text-[10px] font-semibold tracking-tight text-white/75">{code}</span>
        ) : (
          <Globe className="w-3.5 h-3.5 text-white/45" />
        )}
      </div>
    );
  }
);
