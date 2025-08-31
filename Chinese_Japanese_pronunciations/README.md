# 中古汉语、现代汉语、现代日语读音比照表

[【井蛙语海】中古汉语、现代汉语、现代日语读音比照表](https://zenith-john.github.io/post/frog_in_well_talking_about_sea_pronunciation_comparison/) 所使用的程序。

## 使用方法

```bash
python3 main.py >> output.txt
node combine.js >> table.md
```

## 实现

首先使用 JS 从 [常用漢字一覧](https://ja.wikipedia.org/wiki/%E5%B8%B8%E7%94%A8%E6%BC%A2%E5%AD%97%E4%B8%80%E8%A6%A7) 获取常用汉字和现代日语的发音，得到 charset.json 文件。同时使用命令行得到 charset.txt 文件。

main.py 使用 Selenium 实现了从 [字統网](https://zi.tools) 抓取相关的官话和广韵数据。

combine.js 使用了库 [WanaKana](https://github.com/WaniKani/WanaKana) 进行假名和罗马字的替换，同时使用单表替换得到对应的国际音标，并将所得到的数据整理成 markdown 的表格。
