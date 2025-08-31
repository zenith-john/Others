from selenium import webdriver
from selenium.common import NoSuchElementException, ElementNotInteractableException
from selenium.webdriver.common.keys import Keys
from selenium.webdriver.firefox.options import Options
from selenium.webdriver.firefox.service import Service as FirefoxService
from selenium.webdriver.support.ui import WebDriverWait
import time
from webdriver_manager.firefox import GeckoDriverManager

# Initialize chartable
charset = []
with open("charset.txt", "r") as f:
    charset = f.readline()

charset = charset[1900:]
# print(charset)
# Initialize browser
options = Options()
options.add_argument("--headless")
driver = webdriver.Firefox(service=FirefoxService(GeckoDriverManager().install()), options=options)
driver.get("https://zi.tools/?secondary=yin")
input = driver.find_element("xpath", "/html/body/div/div/div[2]/span/div/div/div[3]/div[2]/div[1]/input")
cnt = 1

with open("output.txt", "a") as f:
    # Main cycle
    for char in charset:
        input.clear()
        input.send_keys(char, Keys.RETURN)
        driver.implicitly_wait(10)
        time.sleep(2)
        guan = driver.find_elements("xpath","/html/body/div/div/div[2]/span/div/div/div[3]/div[3]/div[2]/div/div[1]/div[3]/span/div")
        if len(guan) > 0 and guan[0].text == "官話":
            modern_Chinese_pinyins = driver.find_elements("xpath", "/html/body/div[1]/div/div[2]/span/div/div/div[3]/div[3]/div[2]/div/div[1]/div[4]/div/div/span[1]")
            modern_Chinese_IPAs = driver.find_elements("xpath", "/html/body/div[1]/div/div[2]/span/div/div/div[3]/div[3]/div[2]/div/div[1]/div[4]/div/div/span[2]")
            pinyin = list(map(lambda x : x.text, modern_Chinese_pinyins))
            IPA = list(map(lambda x: x.text, modern_Chinese_IPAs))
        else:
            pinyin = []
            IPA = []
        guangyun = driver.find_elements("xpath", "/html/body/div/div/div[2]/span/div/div/div[3]/div[3]/div[2]/div/div[1]/div[13]/span/div")
        if len(guangyun) > 0 and guangyun[0].text == "廣韻":
            ancient_Chinese = driver.find_elements("xpath", "/html/body/div/div/div[2]/span/div/div/div[3]/div[3]/div[2]/div/div[1]/div[14]/div/div/div/span[2]")
            tones = driver.find_elements("xpath", "/html/body/div/div/div[2]/span/div/div/div[3]/div[3]/div[2]/div/div[1]/div[14]/div/div/div/span[1]")
            ancient_pron = []
            for pron, tone in zip(ancient_Chinese, tones):
                ancient_pron.append(pron.text + tone.text[-1])
        else:
            ancient_pron = []
        f.write(char + "," + str(pinyin) + "," +  str(IPA) + "," + str(ancient_pron) + "\n")
        print(cnt)
        cnt += 1
        if cnt % 100 == 0:
            f.flush()

driver.quit()
