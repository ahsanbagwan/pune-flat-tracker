# Build stage: compile the jar with Maven
FROM maven:3.9-eclipse-temurin-17 AS build
WORKDIR /app
COPY pom.xml .
RUN mvn -B -q dependency:go-offline
COPY src ./src
RUN mvn -B -q -DskipTests package

# Run stage: small JRE image
FROM eclipse-temurin:17-jre
WORKDIR /app
COPY --from=build /app/target/flat-tracker-api-0.1.0.jar app.jar
ENV JAVA_OPTS="-Xmx300m"
EXPOSE 8080
CMD ["sh", "-c", "java $JAVA_OPTS -jar app.jar"]
