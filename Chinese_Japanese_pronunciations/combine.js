const data = require('./charset.json')
const wanakana = require('wanakana')
const fs = require('fs')
const readline = require('readline')

header = "| 单字 | 现代汉语 | 汉语音标 | 中古汉语 | 日语音标 | 罗马音 |\n| - | - | - | - | - | - |"
console.log(header)

function romajiToIPA (str){
  let replaceTable = {
    "n" : "ɴ",
    "u" : "ɯ",
    "r" : "ɾ",
    "sh": "ɕ",
    "ch": "tɕ",
    "y" : "j",
    "w" : "ɰᵝ",
    "f" : "ɸ",
  }
  for(key in replaceTable) {
    str = str.replaceAll(key, replaceTable[key])
  }
  return str
}

const file = readline.createInterface({
  input: fs.createReadStream('output.txt')
})
cnt = 0
file.on('line', (line) => {
  let part = line.split(/[\[\]]/)
  let charA = part[0].slice(0, -1);
  let pinyin = part[1].replaceAll("'", "")
  let IPA = part[3].replaceAll("'", "")
  let old = part[5].replaceAll("'", "")
  let pair = data.charset[cnt]
  let char = pair[0]
  if (char != charA) {
    console.error("Character " + char + " " + charA + " not matching!")
  }
  let pron = pair[1].split("、")[0]
  let romaji = wanakana.toRomaji(pron)
  let jaIPA = romajiToIPA(romaji)
  console.log("|" + [char, pinyin, IPA, old, jaIPA, romaji].join("|") + "|")
  cnt = cnt + 1
})



