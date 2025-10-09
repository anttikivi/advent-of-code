#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

// Space reserved for each line.
#define LINE_BUFFER 200
#define NAME_BUFFER 16

// One row of the input.
struct potential {
  char* person;
  char* next_to;
  int effect;
};

bool contains(char** arr, char* s, size_t n) {
  for (size_t i = 0; i < n; i++) {
    if (strcmp(arr[i], s) == 0) {
      return true;
    }
  }
  return false;
}

int main(void) {
  printf("***         Advent of Code 2015         ***\n");
  printf("--- Day 13: Knights of the Dinner Table ---\n");

  FILE* fp = fopen("input/day-13.txt", "r");
  if (fp == NULL) {
    perror("error opening file");
    return EXIT_FAILURE;
  }

  clock_t start = clock();

  char** people;
  int i = 0;
  int num_people = 0;
  bool people_initialized = false;

  // Variables for each loop.
  char line[LINE_BUFFER];
  char name[NAME_BUFFER];
  char gain_lose[5]; // "lose" or "gain" and the null terminator
  int point_change;
  char next_to[NAME_BUFFER];
  while (fgets(line, sizeof(line), fp)) {
    char prev_name[NAME_BUFFER];
    if (i > 0 && !people_initialized) {
      strncpy(prev_name, name, NAME_BUFFER);
    }
    sscanf(line, "%s would %s %d happiness units by sitting next to %s.", name,
           gain_lose, &point_change, next_to);
    next_to[strlen(next_to) - 1] = '\0';

    if (strcmp(prev_name, name) != 0 && !people_initialized && i > 0) {
      num_people = i + 1;

      // Allocate for each person's name.
      people = malloc(num_people * sizeof(char*));
      for (int j = 0; j < num_people; j++) {
        people[j] = malloc(NAME_BUFFER * sizeof(char));
      }

      people_initialized = true;
      i = 0;

      people[i] = strncpy(people[i], prev_name, NAME_BUFFER);
      i++;
    }

    // printf("%s\n", name);
    // printf("%s\n", gain_lose);
    // printf("%d\n", point_change);
    // printf("Next to: %s\n", next_to);
    // printf("There are total of %d participants\n", num_people);
    if (people_initialized) {
      if (!contains(people, name, num_people)) {
        people[i] = strncpy(people[i], name, NAME_BUFFER);
        i++;
      }
    } else {
      i++;
    }
  }

  for (int i = 0; i < num_people; i++) {
    printf("Person %d: %s\n", i, people[i]);
  }

  fclose(fp);

  for (int i = 0; i < num_people; i++) {
    free(people[i]);
  }
  free(people);

  clock_t end = clock();
  double elapsed = (double)(end - start) / CLOCKS_PER_SEC;

  printf("Part 1 ran for %f seconds\n", elapsed);

  return EXIT_SUCCESS;
}
