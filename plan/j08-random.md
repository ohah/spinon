# J08 운영체제 난수 API 비교 계획

[Web Cryptography API](https://www.w3.org/TR/webcrypto-2/#Crypto-method-getRandomValues)와 로컬 루프백에서 실행한 Chrome 159의 [동일한 입력](../spikes/js-compat/crypto.js)을 사용한다. Android·iOS의 플랫폼 표준 라이브러리 난수 API만 사용한다. Math.random과 앱 코드가 제공하는 임의의 대체 소스를 쓰지 않는다.

정수형 뷰별 반환 동일성·오프셋 양쪽 보존·빈 뷰와 65,536바이트 경계, 잘못된 수신자와 타입, 예외 종류를 대조한다. 정한 한도를 넘거나 잘못된 타입이면 대상 바이트를 그대로 둔다. UUID는 소문자 텍스트 형식, 버전과 variant, 호출 동작을 확인한다. 원본 난수나 식별자는 기록하지 않는다. 관측만으로 난수 품질·보안성·제품의 안전한 컨텍스트 정책을 판정하지 않는다.
