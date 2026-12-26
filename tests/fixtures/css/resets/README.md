# 비교에 쓰는 초기화 CSS

npm에 배포된 파일을 그대로 담았다. 페이지가 처음부터 넣는 규칙을 고치지 않고 쓸 수 있는지 Chrome과 비교하는 데만 쓰고, 앱에는 넣지 않는다.

| 파일 | 꾸러미 | 라이선스 |
| --- | --- | --- |
| [normalize.css](normalize.css) | `normalize.css 8.0.1`의 `normalize.css` | MIT |
| [modern-normalize.css](modern-normalize.css) | `modern-normalize 3.0.1`의 `modern-normalize.css` | MIT |
| [bootstrap-reboot.css](bootstrap-reboot.css) | `bootstrap 5.3.9`의 `dist/css/bootstrap-reboot.css` | MIT |
| [tailwind-3-preflight.css](tailwind-3-preflight.css) | `tailwindcss 3.4.17`의 `src/css/preflight.css` | MIT |
| [tailwind-4-preflight.css](tailwind-4-preflight.css) | `tailwindcss 4.3.5`의 `preflight.css` | MIT |
| [sanitize.css](sanitize.css) | `sanitize.css 13.0.0`의 `sanitize.css` | CC0-1.0 |
| [the-new-css-reset.css](the-new-css-reset.css) | `the-new-css-reset 1.11.3`의 `css/reset.css` | MIT |
| [destyle.css](destyle.css) | `destyle.css 4.0.1`의 `destyle.css` | MIT |
| [ress.css](ress.css) | `ress 6.0.0`의 `ress.css` | MIT |

Tailwind의 두 파일은 도구가 채우는 `theme()`를 기본값으로 바꾸었다. 끝에 있던 소스맵 주석은 뺐다. 라이선스 전문은 [LICENSES.txt](LICENSES.txt)에 있다.
