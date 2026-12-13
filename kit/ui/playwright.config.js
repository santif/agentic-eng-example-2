import {defineConfig} from '@playwright/test'
export default defineConfig({
 testDir:'tests',timeout:20000,
 use:{baseURL:'http://127.0.0.1:16961',launchOptions:{executablePath:process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH}},
 webServer:{command:'python3 -m http.server 16961 --bind 127.0.0.1 --directory storybook-static',port:16961,stderr:'ignore'}
})
